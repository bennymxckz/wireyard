import { editor, type Editor } from './editor.svelte';

/** Colours for parts with wires that are hard to follow, kept apart from the power colours. */
const COLOURS = ['--trace-1', '--trace-2', '--trace-3', '--trace-4', '--trace-5'];

/** A wire needs a colour when it skips past a column, runs backwards or drops this far. */
const SKIP = 160;
const DROP = 240;

/** Extra room around a wire within which another wire counts as close. */
const NEAR = 40;

interface Box {
    left: number;
    right: number;
    top: number;
    bottom: number;
}

function near(a: Box, b: Box): boolean {
    return (
        a.left < b.right + NEAR &&
        b.left < a.right + NEAR &&
        a.top < b.bottom + NEAR &&
        b.top < a.bottom + NEAR
    );
}

function size(box: Box): number {
    return box.right - box.left + box.bottom - box.top;
}

export class Traces {
    private editor: Editor;

    constructor(editor: Editor) {
        this.editor = editor;
    }

    /** Wires that are long or run backwards, keyed by wire id, with the part they leave. */
    private long = $derived.by(() => {
        const nodes = new Map(this.editor.nodes.map((n) => [n.id, n]));
        const long = new Map<string, { source: string; box: Box }>();
        for (const edge of this.editor.edges) {
            const from = nodes.get(edge.source);
            const to = nodes.get(edge.target);
            if (!from || !to) continue;
            const startX = from.position.x + (from.measured?.width ?? 0);
            const startY = from.position.y + (from.measured?.height ?? 0) / 2;
            const endX = to.position.x;
            const endY = to.position.y + (to.measured?.height ?? 0) / 2;
            if (endX - startX <= SKIP && endX > startX && Math.abs(endY - startY) <= DROP) continue;
            long.set(edge.id, {
                source: edge.source,
                box: {
                    left: Math.min(startX, endX),
                    right: Math.max(startX, endX),
                    top: Math.min(startY, endY),
                    bottom: Math.max(startY, endY),
                },
            });
        }
        return long;
    });

    /**
     * A colour for each part that has a long wire leaving it, keyed by part id.
     * Parts whose wires pass close to each other get different colours where
     * possible.
     */
    parts = $derived.by(() => {
        const spans = new Map<string, Box>();
        for (const { source, box } of this.long.values()) {
            const span = spans.get(source);
            spans.set(
                source,
                span
                    ? {
                          left: Math.min(span.left, box.left),
                          right: Math.max(span.right, box.right),
                          top: Math.min(span.top, box.top),
                          bottom: Math.max(span.bottom, box.bottom),
                      }
                    : box,
            );
        }
        // Widest first, so the parts whose wires cross the most get the widest choice.
        const order = [...spans].sort((a, b) => size(b[1]) - size(a[1]));

        const colours = new Map<string, string>();
        const placed: { box: Box; colour: number }[] = [];
        for (const [part, box] of order) {
            const used = new Array<number>(COLOURS.length).fill(0);
            for (const other of placed) {
                if (near(box, other.box)) used[other.colour]++;
            }
            const colour = used.indexOf(Math.min(...used));
            placed.push({ box, colour });
            colours.set(part, `var(${COLOURS[colour]})`);
        }
        return colours;
    });

    /** The colour of each long wire, the same as the part it leaves, keyed by wire id. */
    colours = $derived(
        new Map([...this.long].map(([id, { source }]) => [id, this.parts.get(source) ?? ''])),
    );

    /** The colour of the wire at each end, keyed by `part.port`, so its ports match. */
    ports = $derived.by(() => {
        const ports = new Map<string, string>();
        for (const edge of this.editor.edges) {
            const colour = this.colours.get(edge.id);
            if (!colour) continue;
            ports.set(`${edge.source}.${edge.sourceHandle}`, colour);
            ports.set(`${edge.target}.${edge.targetHandle}`, colour);
        }
        return ports;
    });
}

export const traces = new Traces(editor);
