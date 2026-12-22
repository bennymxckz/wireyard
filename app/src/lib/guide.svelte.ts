import { invoke } from '@tauri-apps/api/core';
import { isToggle } from './catalog';
import { editor } from './editor.svelte';

/** Width and height of a part on the map. */
export const TILE = 44;

interface Port {
    part: string;
    /** As shown in game. */
    name: string;
}

export interface GuideWire {
    from: Port;
    to: Port;
}

export interface GuideStep {
    part: string;
    column: number;
    y: number;
    wires: GuideWire[];
}

class Guide {
    open = $state(false);
    steps = $state.raw<GuideStep[]>([]);
    /** Steps finished, or -1 while showing what to bring. */
    done = $state(-1);
    /** The circuit the steps are for. */
    private circuitKey = $state('');
    outdated = $derived(this.circuitKey !== editor.circuitKey);

    current = $derived<GuideStep | undefined>(this.steps[this.done]);

    /** Each part's number in the guide, keyed by part id. */
    numbers = $derived(new Map(this.steps.map((step, i) => [step.part, i + 1])));

    /** How many of each kind of part the circuit takes, most first. */
    kinds = $derived.by(() => {
        const counts = new Map<string, number>();
        for (const node of editor.nodes) {
            counts.set(node.data.kind, (counts.get(node.data.kind) ?? 0) + 1);
        }
        return [...counts].sort((a, b) => b[1] - a[1]);
    });

    /** Opens the guide where it was left, or at the start if the circuit has changed. */
    async start() {
        if (this.outdated) {
            await this.load();
            this.done = -1;
        }
        this.open = true;
    }

    /** Works out the steps again after the circuit has changed, staying at the same part. */
    async reload() {
        const part = this.current?.part;
        await this.load();
        this.done = this.steps.findIndex((step) => step.part === part);
    }

    private async load() {
        const key = editor.circuitKey;
        this.steps = await invoke<GuideStep[]>('guide', { circuit: editor.circuit, size: TILE });
        this.circuitKey = key;
    }

    next() {
        if (this.done + 1 < this.steps.length) {
            this.done++;
        } else {
            this.open = false;
            this.done = -1;
        }
    }

    back() {
        this.done = Math.max(this.done - 1, -1);
    }

    kind(part: string): string {
        return editor.nodes.find((n) => n.id === part)?.data.kind ?? '';
    }

    /** What to set on a part in game, as the text around each value. */
    settings(part: string): { before: string; value: string; after: string }[] {
        const node = editor.nodes.find((n) => n.id === part);
        const params = Object.entries(editor.spec(node?.data.kind ?? '')?.params ?? {});
        return params.flatMap(([name, param]) => {
            const value = node?.data.params[name] ?? param.default;
            if (!param.instruction || (isToggle(param) && !value)) return [];
            const [before, after] = param.instruction.split('{}');
            return [{ before, value: after === undefined ? '' : `${value}`, after: after ?? '' }];
        });
    }
}

export const guide = new Guide();
