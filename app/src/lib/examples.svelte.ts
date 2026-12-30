import { invoke } from '$platform';
import type { DocumentData } from './document.svelte';
import { TILE, type GuideStep } from './map';
import type { Snapshot } from './sim.svelte';

/** A circuit that comes with Wireyard. */
export interface Example extends DocumentData {
    name: string;
    about: string;
    steps: GuideStep[];
    /** The circuit once it has settled. */
    snapshot: Snapshot;
}

class Examples {
    open = $state(false);
    all = $state.raw<Example[]>([]);
    /** The one being looked at. */
    shown = $state.raw<Example>();

    async start() {
        this.open = true;
        this.shown = undefined;
        await this.load();
    }

    async load() {
        if (!this.all.length) this.all = await invoke<Example[]>('examples', { size: TILE });
    }
}

export const examples = new Examples();
