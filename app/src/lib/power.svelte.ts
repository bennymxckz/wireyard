import { editor, splitPort, type CircuitData, type Editor } from './editor.svelte';
import { sim, type PartState, type Sim } from './sim.svelte';

/** Where the power in a part comes from: sources that make it, batteries, or both. */
export type Origin = 'generated' | 'battery' | 'mixed';

function merge(a: Origin | undefined, b: Origin): Origin {
    return a === undefined || a === b ? b : 'mixed';
}

/** The origin of the power in every part of a circuit that has some. */
export function powerOrigins(
    circuit: CircuitData,
    states: Record<string, PartState>,
): Map<string, Origin> {
    const kinds = new Map(circuit.parts.map((part) => [part.id, part.kind]));
    const feeds = new Map<string, string[]>();
    for (const wire of circuit.wires) {
        const [source, output] = splitPort(wire.from);
        const [target] = splitPort(wire.to);
        const value = states[source]?.outputs[output] ?? 0;
        if (value > 0) feeds.set(target, [...(feeds.get(target) ?? []), source]);
    }

    const origins = new Map<string, Origin>();
    const visiting = new Set<string>();
    const trace = (id: string): Origin | undefined => {
        if (origins.has(id)) return origins.get(id);
        const spec = editor.spec(kinds.get(id) ?? '');
        if (!spec || visiting.has(id)) return;
        let origin: Origin | undefined;
        if (spec.battery) origin = 'battery';
        else if (spec.category === 'source') origin = 'generated';
        else {
            visiting.add(id);
            for (const from of feeds.get(id) ?? []) {
                const upstream = trace(from);
                if (upstream) origin = merge(origin, upstream);
            }
            visiting.delete(id);
        }
        if (origin) origins.set(id, origin);
        return origin;
    };
    for (const id of kinds.keys()) trace(id);
    return origins;
}

/** Whether a part is running: switched on, or passing or giving out power. */
export function isPowered(state: PartState | undefined): boolean {
    if (!state) return false;
    if (state.on != null) return state.on;
    return [...Object.values(state.outputs), ...Object.values(state.inputs)].some((v) => v > 0);
}

export class Power {
    private editor: Editor;
    private sim: Sim;
    origins = $derived.by(() => powerOrigins(this.editor.circuit, this.sim.snapshot.parts));

    constructor(editor: Editor, sim: Sim) {
        this.editor = editor;
        this.sim = sim;
    }
}

export const power = new Power(editor, sim);
