import { editor } from './editor.svelte';

/** Colours for wires that are hard to follow, kept apart from the power colours. */
const COLOURS = ['--trace-1', '--trace-2', '--trace-3', '--trace-4', '--trace-5'];

/** A wire needs a colour when it skips past a column, runs backwards or drops this far. */
const SKIP = 160;
const DROP = 240;

/** Extra room around a wire within which another wire counts as close. */
const NEAR = 40;

interface Box {
    id: string;
    left: number;
    right: number;
    top: number;
    bottom: number;
}

class Traces {
    /**
     * A colour for each wire that is long or runs backwards, keyed by wire id.
     * Wires that pass close to each other get different colours where possible.
     */
    colours = $derived.by(() => {
        const nodes = new Map(editor.nodes.map((n) => [n.id, n]));
        const boxes: Box[] = [];
        for (const edge of editor.edges) {
            const from = nodes.get(edge.source);
            const to = nodes.get(edge.target);
            if (!from || !to) continue;
            const startX = from.position.x + (from.measured?.width ?? 0);
            const startY = from.position.y + (from.measured?.height ?? 0) / 2;
            const endX = to.position.x;
            const endY = to.position.y + (to.measured?.height ?? 0) / 2;
            if (endX - startX <= SKIP && endX > startX && Math.abs(endY - startY) <= DROP) continue;
            boxes.push({
                id: edge.id,
                left: Math.min(startX, endX),
                right: Math.max(startX, endX),
                top: Math.min(startY, endY),
                bottom: Math.max(startY, endY),
            });
        }
        // Longest first, so the wires that cross the most get the widest choice.
        boxes.sort(
            (a, b) => b.right - b.left + b.bottom - b.top - (a.right - a.left + a.bottom - a.top),
        );

        const colours = new Map<string, string>();
        const placed: (Box & { colour: number })[] = [];
        for (const box of boxes) {
            const used = new Array<number>(COLOURS.length).fill(0);
            for (const other of placed) {
                if (
                    box.left < other.right + NEAR &&
                    other.left < box.right + NEAR &&
                    box.top < other.bottom + NEAR &&
                    other.top < box.bottom + NEAR
                ) {
                    used[other.colour]++;
                }
            }
            const colour = used.indexOf(Math.min(...used));
            placed.push({ ...box, colour });
            colours.set(box.id, `var(${COLOURS[colour]})`);
        }
        return colours;
    });

    /** The colour of the wire at each end, keyed by `part.port`, so its ports match. */
    ports = $derived.by(() => {
        const ports = new Map<string, string>();
        for (const edge of editor.edges) {
            const colour = this.colours.get(edge.id);
            if (!colour) continue;
            ports.set(`${edge.source}.${edge.sourceHandle}`, colour);
            ports.set(`${edge.target}.${edge.targetHandle}`, colour);
        }
        return ports;
    });
}

export const traces = new Traces();
