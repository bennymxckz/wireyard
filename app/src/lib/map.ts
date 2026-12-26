/** Width and height of a part on the map. */
export const TILE = 44;

const COLUMN = 76;
const PADDING = 24;

interface Port {
    part: string;
    port: string;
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

/** Where to draw a circuit's parts and wires on a map of it. */
export function layoutMap(steps: GuideStep[]) {
    const tiles = steps.map(({ part, column, y }) => ({
        part,
        x: PADDING + column * COLUMN,
        y: PADDING + y,
    }));
    const at = new Map(tiles.map((t) => [t.part, t]));
    const all = steps.flatMap((step, i) => step.wires.map((wire) => ({ wire, step: i })));

    // Wires meeting at a part are spread out in the order of where they lead.
    function level(wire: GuideWire, end: 'from' | 'to'): number {
        const other = end === 'from' ? 'to' : 'from';
        const part = wire[end].part;
        const ends = all
            .map((w) => w.wire)
            .filter((w) => w[end].part === part)
            .sort((a, b) => at.get(a[other].part)!.y - at.get(b[other].part)!.y);
        return at.get(part)!.y + (TILE * (ends.indexOf(wire) + 1)) / (ends.length + 1);
    }

    function path(wire: GuideWire): string {
        const [x1, y1] = [at.get(wire.from.part)!.x + TILE, level(wire, 'from')];
        const [x2, y2] = [at.get(wire.to.part)!.x, level(wire, 'to')];
        if (x2 < x1) {
            // Under the numbers of the parts it leads back past.
            const low = Math.max(at.get(wire.from.part)!.y, at.get(wire.to.part)!.y) + TILE + 24;
            const right = `C${x1 + 24} ${y1} ${x1 + 24} ${low} ${x1} ${low}`;
            const left = `C${x2 - 24} ${low} ${x2 - 24} ${y2} ${x2} ${y2}`;
            return `M${x1} ${y1}${right}H${x2}${left}`;
        }
        return `M${x1} ${y1}C${x1 + 18} ${y1} ${x2 - 18} ${y2} ${x2} ${y2}`;
    }

    return {
        tiles,
        /** Wires with the step they're run in. */
        wires: all.map(({ wire, step }) => ({ ...wire, step, d: path(wire) })),
        width: Math.max(...tiles.map((t) => t.x)) + TILE + PADDING,
        height: Math.max(...tiles.map((t) => t.y)) + TILE + PADDING,
    };
}
