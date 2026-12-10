import { editor } from './editor.svelte';
import { sim } from './sim.svelte';

/** Where the power in a part comes from: sources that make it, batteries, or both. */
export type Origin = 'generated' | 'battery' | 'mixed';

function merge(a: Origin | undefined, b: Origin): Origin {
    return a === undefined || a === b ? b : 'mixed';
}

class Power {
    /** The origin of the power in every part that has some. */
    origins = $derived.by(() => {
        const feeds = new Map<string, string[]>();
        for (const edge of editor.edges) {
            const value = sim.snapshot.parts[edge.source]?.outputs[edge.sourceHandle ?? ''] ?? 0;
            if (value > 0) feeds.set(edge.target, [...(feeds.get(edge.target) ?? []), edge.source]);
        }

        const origins = new Map<string, Origin>();
        const visiting = new Set<string>();
        const trace = (id: string): Origin | undefined => {
            if (origins.has(id)) return origins.get(id);
            const node = editor.nodes.find((n) => n.id === id);
            const spec = node && editor.spec(node.data.kind);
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
        for (const node of editor.nodes) trace(node.id);
        return origins;
    });

    /** Whether a part is running: switched on, or passing or giving out power. */
    powered(id: string): boolean {
        const live = sim.snapshot.parts[id];
        if (!live) return false;
        if (live.on != null) return live.on;
        return [...Object.values(live.outputs), ...Object.values(live.inputs)].some((v) => v > 0);
    }
}

export const power = new Power();
