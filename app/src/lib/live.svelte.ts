import { invoke } from '@tauri-apps/api/core';
import { listen } from '@tauri-apps/api/event';
import { editor, type Edit } from './editor.svelte';
import { sim } from './sim.svelte';

type LiveEvent =
    | { event: 'connected' }
    | { event: 'edited'; edits: Edit[]; summary: string; revision: number }
    | { event: 'stepped' }
    | { event: 'arrange' };

/** Lets an AI tool work on the open circuit. Always off when the app starts. */
class Live {
    status = $state<'off' | 'waiting' | 'connected'>('off');
    /** What the AI tool did last. */
    latest = $state<string>();
    error = $state<string>();
    /** The last AI edit that is on the canvas. */
    revision = $state(0);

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
}

export const live = new Live();

export function watchLive() {
    $effect(() => {
        const unlisten = listen<LiveEvent>('live', ({ payload }) => live.receive(payload));
        return () => void unlisten.then((stop) => stop());
    });
}
