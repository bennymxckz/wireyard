import { invoke } from '$platform';
import type { CircuitData } from './editor.svelte';

export type Cut = 'loop' | 'self_feed' | 'too_deep';

export interface PartState {
    on: boolean | null;
    inputs: Record<string, number>;
    outputs: Record<string, number>;
    cuts: Record<string, Cut>;
    /** Battery charge in rW·min. */
    charge: number | null;
    count: number | null;
    fuel: number | null;
}

/** A likely mistake in the circuit. */
export type Warning = { part: string } & (
    | { kind: 'cut'; input: string; reason: Cut }
    | { kind: 'underpowered'; gets: number; needs: number }
    | { kind: 'overloaded'; gets: number; amount: number }
    | { kind: 'unpowered' }
);

export interface Snapshot {
    ticks: number;
    settled: boolean;
    parts: Record<string, PartState>;
    /** Most serious first. */
    warnings: Warning[];
    /** Whether each check holds, or `null` if it can't be tested. */
    checks: (boolean | null)[];
}

export const speeds = [1, 2, 5, 10];

export const cutReasons: Record<Cut, string> = {
    loop: 'Short circuit: this wire closes a loop of 8 parts or fewer',
    self_feed: 'This root combiner is fed by its own output',
    too_deep: 'More than 15 parts upstream of this root combiner',
};

export class Sim {
    snapshot = $state.raw<Snapshot>({
        ticks: 0,
        settled: true,
        parts: {},
        warnings: [],
        checks: [],
    });
    errors = $state.raw<string[]>([]);
    playing = $state(true);
    speed = $state(1);
    private busy = false;
    /** Whether this runs the example being looked at, not the open circuit. */
    private example: boolean;

    constructor(example = false) {
        this.example = example;
    }

    /**
     * `revision` is the last AI edit that `circuit` includes. A `fresh` circuit
     * starts from scratch instead of keeping the power of the one before.
     */
    async load(circuit: CircuitData, revision: number, fresh: boolean) {
        try {
            this.snapshot = await this.invoke('load', { circuit, revision, fresh });
            this.errors = [];
        } catch (e) {
            this.errors = Array.isArray(e) ? e.map(String) : [String(e)];
        }
    }

    step(ticks = 1) {
        return this.run('step', { ticks });
    }

    settle() {
        return this.run('settle');
    }

    async press(part: string) {
        this.snapshot = await this.invoke('press', { part });
    }

    async flip(part: string) {
        this.snapshot = await this.invoke('flip', { part });
    }

    private invoke(command: string, args?: Record<string, unknown>) {
        return invoke<Snapshot>(command, { ...args, example: this.example });
    }

    private async run(command: string, args?: Record<string, unknown>) {
        if (this.busy) return;
        this.busy = true;
        try {
            this.snapshot = await this.invoke(command, args);
        } finally {
            this.busy = false;
        }
    }
}

export const sim = new Sim();
