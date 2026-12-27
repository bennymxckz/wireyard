import { invoke } from '$platform';
import type { useSvelteFlow } from '@xyflow/svelte';
import { MADE_ROOM, type Editor } from './editor.svelte';

export type Points = Record<string, [number, number]>;

interface Size {
    width: number;
    height: number;
    /** How far down the first port is. */
    port: number;
}

export type Sizes = Record<string, Size>;

/** Moves parts apart when they're drawn at a new size, keeping the layout they're in. */
export class Room {
    /** The last layout the user made, and how big its parts were if that's known. */
    private own: { positions: Points; sizes?: Sizes } = { positions: {} };
    /** The same layout with room made in it. */
    private made: Points = {};

    constructor(
        private editor: Editor,
        private getInternalNode: ReturnType<typeof useSvelteFlow>['getInternalNode'],
    ) {}

    /** The sizes of the parts drawn so far. */
    sizes(): Sizes {
        const sizes: Sizes = {};
        for (const { id } of this.editor.nodes) {
            const node = this.getInternalNode(id);
            const { source, target } = node?.internals.handleBounds ?? {};
            const ports = [...(source ?? []), ...(target ?? [])].map((p) => p.y + p.height / 2);
            if (!node?.measured.width || !node.measured.height || !ports.length) continue;
            sizes[id] = {
                width: Math.round(node.measured.width),
                height: Math.round(node.measured.height),
                port: Math.round(Math.min(...ports)),
            };
        }
        return sizes;
    }

    /**
     * Makes room for the parts at their size now. Always starts from the user's
     * own layout, so going back to the design it was made in brings it back.
     * Without the sizes `before`, only parts that overlap make others move.
     * Returns whether any part moved.
     */
    async make(before?: Sizes): Promise<boolean> {
        const now: Points = {};
        for (const { id, position } of this.editor.nodes) now[id] = [position.x, position.y];
        if (!same(now, this.own.positions) && !same(now, this.made)) {
            this.own = { positions: now, sizes: before };
        }
        const { positions, sizes } = this.own;
        const after = this.sizes();
        const rounded: Points = {};
        for (const [id, [x, y]] of Object.entries(positions)) {
            rounded[id] = [Math.round(x), Math.round(y)];
        }
        const moved = await invoke<Points>('make_room', {
            circuit: this.editor.circuit,
            positions: rounded,
            before: sizes ?? after,
            after,
        });
        this.made = {};
        for (const [id, [x, y]] of Object.entries(positions)) {
            this.made[id] = [x + moved[id][0] - rounded[id][0], y + moved[id][1] - rounded[id][1]];
        }
        if (same(now, this.made)) {
            // Just opened, and the parts fit as they are, so go by the size they are now.
            if (!before) this.own.sizes = after;
            return false;
        }
        this.editor.moveParts(this.made, true, MADE_ROOM);
        return true;
    }
}

function same(a: Points, b: Points): boolean {
    const ids = Object.keys(a);
    return (
        ids.length === Object.keys(b).length &&
        ids.every((id) => b[id] && a[id][0] === b[id][0] && a[id][1] === b[id][1])
    );
}
