import { createContext } from 'svelte';
import type { Editor } from './editor.svelte';
import type { Labels } from './labels.svelte';
import type { Power } from './power.svelte';
import type { Sim } from './sim.svelte';
import type { Traces } from './traces.svelte';

/** A circuit on a canvas, and its simulation. */
export interface Running {
    editor: Editor;
    sim: Sim;
    power: Power;
    traces: Traces;
    labels: Labels;
}

/** What the parts and wires on a canvas belong to. */
export const [getRunning, setRunning] = createContext<Running>();
