import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { editor, type Edit } from './editor.svelte';
import { sim } from './sim.svelte';

type LiveEvent =
    | { event: 'connected' }
    | { event: 'edited'; edits: Edit[]; summary: string; revision: number }
    | { event: 'stepped' }
    | { event: 'arrange' };

/** Milliseconds between one part or wire of an edit appearing and the next. */
const STEP = 150;
/** The longest a whole edit takes to appear. */
const LONGEST = 3000;
/** How long a changed part stays highlighted. */
const HIGHLIGHT = 1200;

interface Change {
    /** Milliseconds until it shows. */
    delay: number;
    /** Whether the part or wire is new, and hidden until then. */
    added: boolean;
}

/** Lets an AI tool work on the open circuit. Always off when the app starts. */
class Live {
    status = $state<'off' | 'waiting' | 'connected'>('off');
    /** What the AI tool did last. */
    latest = $state<string>();
    error = $state<string>();
    /** The last AI edit that is on the canvas. */
    revision = $state(0);
    /** Parts and wires that the canvas is still showing the user, by id. */
    changes = $state.raw(new Map<string, Change>());
    private shownBy = 0;

    async start() {
        this.revision = 0;
        this.latest = undefined;
        this.error = undefined;
        this.status = 'waiting';
        try {
            await invoke('start_live');
        } catch (e) {
            this.status = 'off';
            this.error = String(e);
        }
    }

    async stop() {
        await invoke('stop_live');
        this.status = 'off';
    }

    receive(event: LiveEvent) {
        switch (event.event) {
            case 'connected':
                this.status = 'connected';
                break;
            case 'edited':
                this.show(event.edits);
                editor.apply(event.edits, `AI: ${event.summary}`);
                this.latest = event.summary;
                this.revision = event.revision;
                break;
            case 'stepped':
                sim.step(0);
                break;
            case 'arrange':
                editor.rearrange = 'AI: arranged the circuit';
                this.latest = 'arranged the circuit';
                break;
        }
    }

    // The whole edit is made at once, but appears one step at a time so the
    // user can follow it. An edit that comes meanwhile waits its turn.
    private show(edits: Edit[]) {
        const steps = edits.flatMap((edit) => {
            if (edit.do === 'add') return { id: edit.id, added: true };
            if (edit.do === 'set') return { id: edit.part, added: false };
            if (edit.do !== 'connect') return [];
            return { id: `${edit.from.trim()}->${edit.to.trim()}`, added: true };
        });
        const now = Date.now();
        const start = Math.max(0, this.shownBy - now);
        const step = Math.min(STEP, LONGEST / steps.length);
        const changes = new Map(this.changes);
        steps.forEach(({ id, added }, i) => {
            // A new part that is then set only needs to appear.
            if (!changes.get(id)?.added) changes.set(id, { delay: start + i * step, added });
        });
        this.changes = changes;
        const wait = start + steps.length * step;
        this.shownBy = now + wait;
        setTimeout(() => {
            if (Date.now() >= this.shownBy) this.changes = new Map();
        }, wait + HIGHLIGHT);
    }
}

export const live = new Live();

export function watchLive() {
    $effect(() => {
        const unlisten = listen<LiveEvent>('live', ({ payload }) => live.receive(payload));
        return () => void unlisten.then((stop) => stop());
    });
}
