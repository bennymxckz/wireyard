import type { Editor } from './editor.svelte';

/** Size of a reading in canvas pixels: each character, the padding around them, and its height. */
const CHARACTER = 7.2;
const PADDING = 10;
const HEIGHT = 20;
const UNIT = ' rW'.length;

/** Space kept between a reading and other wires, and between two readings. */
const WIRE_GAP = 4;
const LABEL_GAP = 2;

/** How far apart the places tried along a wire are, and the most tried on each side of its middle. */
const STEP = 4;
const TRIES = 100;

const CELL = 64;

/** Where a wire's reading goes, and whether it only has room for the number. */
export interface Place {
    x: number;
    y: number;
    short: boolean;
}

interface Box {
    left: number;
    right: number;
    top: number;
    bottom: number;
}

type Point = [x: number, y: number];

/** A straight piece of a wire, and the box around it. */
interface Segment extends Box {
    wire: string;
    from: Point;
    to: Point;
}

interface Wire {
    /** The ends and control points of its Bézier curve. */
    curve: Point[];
    length: number;
    segments: Segment[];
    /** Digits to leave room for. */
    digits: number;
}

function overlap(a: Box, b: Box): boolean {
    return a.left < b.right && b.left < a.right && a.top < b.bottom && b.top < a.bottom;
}

function crosses({ from, to, ...bounds }: Segment, box: Box): boolean {
    if (!overlap(bounds, box)) return false;
    const [dx, dy] = [to[0] - from[0], to[1] - from[1]];
    const x = (box.left + box.right) / 2 - from[0];
    const y = (box.top + box.bottom) / 2 - from[1];
    const reach = Math.abs(dx) * (box.bottom - box.top) + Math.abs(dy) * (box.right - box.left);
    return Math.abs(dx * y - dy * x) < reach / 2;
}

function around([x, y]: Point, width: number, gap = 0): Box {
    return {
        left: x - width / 2 - gap,
        right: x + width / 2 + gap,
        top: y - HEIGHT / 2 - gap,
        bottom: y + HEIGHT / 2 + gap,
    };
}

function pointAt([a, b, c, d]: Point[], t: number): Point {
    const u = 1 - t;
    const along = (i: 0 | 1) =>
        u * u * u * a[i] + 3 * u * u * t * b[i] + 3 * u * t * t * c[i] + t * t * t * d[i];
    return [along(0), along(1)];
}

function trace(wire: string, path: string, digits: number): Wire {
    const [ax, ay, bx, by, cx, cy, dx, dy] = path.match(/-?[\d.]+(?:e-?\d+)?/g)!.map(Number);
    const curve: Point[] = [
        [ax, ay],
        [bx, by],
        [cx, cy],
        [dx, dy],
    ];
    const length =
        Math.hypot(bx - ax, by - ay) + Math.hypot(cx - bx, cy - by) + Math.hypot(dx - cx, dy - cy);
    // Enough for the segments to stay within half a pixel of the curve.
    const count = Math.ceil(Math.sqrt(1.5 * length));
    const points = Array.from({ length: count + 1 }, (_, i) => pointAt(curve, i / count));
    const segments = points.slice(1).map((to, i) => {
        const from = points[i];
        return {
            wire,
            from,
            to,
            left: Math.min(from[0], to[0]),
            right: Math.max(from[0], to[0]),
            top: Math.min(from[1], to[1]),
            bottom: Math.max(from[1], to[1]),
        };
    });
    return { curve, length, segments, digits };
}

/** Boxes sorted into squares, so the ones near a place are quick to find. */
class Grid<T extends Box> {
    private cells = new Map<number, Set<T>>();

    private *keys({ left, right, top, bottom }: Box) {
        for (let i = Math.floor(left / CELL); i <= Math.floor(right / CELL); i++) {
            for (let j = Math.floor(top / CELL); j <= Math.floor(bottom / CELL); j++) {
                yield i * 1e6 + j;
            }
        }
    }

    add(item: T) {
        for (const key of this.keys(item)) {
            const cell = this.cells.get(key);
            if (cell) cell.add(item);
            else this.cells.set(key, new Set([item]));
        }
    }

    remove(item: T) {
        for (const key of this.keys(item)) this.cells.get(key)?.delete(item);
    }

    some(box: Box, test: (item: T) => boolean): boolean {
        for (const key of this.keys(box)) {
            for (const item of this.cells.get(key) ?? []) if (test(item)) return true;
        }
        return false;
    }
}

/** Places the readings on wires so that none covers another wire, another reading or a part. */
export class Labels {
    private editor: Editor;
    private wires = new Map<string, Wire>();
    private segments = new Grid<Segment>();
    private waiting = false;
    /**
     * Where each reading goes, keyed by wire id: as close to the middle of its
     * wire as there's room. Wires without room for one are left out.
     */
    places = $state.raw(new Map<string, Place>());
    /** The wire the pointer is over, by id. */
    hovered = $state<string>();

    /** Follows the parts on a canvas, for as long as the component it's made in. */
    constructor(editor: Editor) {
        this.editor = editor;
        $effect(() => {
            void editor.nodes;
            this.changed();
        });
    }

    /** Sets the path a wire is drawn along, and the most digits it has had to show. */
    draw(id: string, path: string, digits: number) {
        this.erase(id);
        const wire = trace(id, path, digits);
        for (const segment of wire.segments) this.segments.add(segment);
        this.wires.set(id, wire);
        this.changed();
    }

    remove(id: string) {
        this.erase(id);
        this.wires.delete(id);
        this.changed();
    }

    /** Places the readings again, once every part and wire that changed with this one is done. */
    private changed() {
        if (this.waiting) return;
        this.waiting = true;
        queueMicrotask(() => {
            this.waiting = false;
            this.places = this.place();
        });
    }

    private erase(id: string) {
        for (const segment of this.wires.get(id)?.segments ?? []) this.segments.remove(segment);
    }

    private place() {
        const taken = new Grid<Box>();
        for (const { position, measured } of this.editor.nodes) {
            const { x, y } = position;
            taken.add({
                left: x,
                right: x + (measured?.width ?? 0),
                top: y,
                bottom: y + (measured?.height ?? 0),
            });
        }

        const find = (id: string, { curve, length }: Wire, width: number) => {
            const tries = Math.min(Math.ceil(length / 2 / STEP), TRIES);
            for (let i = 0; i <= tries; i++) {
                for (const side of [-1, 1]) {
                    const point = pointAt(curve, 0.5 + (side * i) / tries / 2);
                    const box = around(point, width);
                    if (taken.some(box, (other) => overlap(other, box))) continue;
                    const space = around(point, width, WIRE_GAP);
                    if (this.segments.some(space, (s) => s.wire !== id && crosses(s, space))) {
                        continue;
                    }
                    return point;
                }
            }
        };

        const places = new Map<string, Place>();
        // Short wires have the fewest places to choose from, so they go first.
        for (const [id, wire] of [...this.wires].sort((a, b) => a[1].length - b[1].length)) {
            for (const short of [false, true]) {
                const width = (wire.digits + (short ? 0 : UNIT)) * CHARACTER + PADDING;
                const point = find(id, wire, width);
                if (!point) continue;
                taken.add(around(point, width, LABEL_GAP));
                const [x, y] = point;
                const last = this.places.get(id);
                // Kept when it's the same, so only the readings that move are drawn again.
                const still = last?.x === x && last.y === y && last.short === short;
                places.set(id, still ? last : { x, y, short });
                break;
            }
        }
        return places;
    }
}
