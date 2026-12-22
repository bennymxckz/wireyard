import type { Connection, Edge, Node, XYPosition } from '@xyflow/svelte';
import { initialValue, type CatalogInfo, type PartInfo } from './catalog';

export interface PartData extends Record<string, unknown> {
    kind: string;
    params: Record<string, number>;
}

export type PartNode = Node<PartData, 'part'>;

export interface CircuitData {
    parts: { id: string; kind: string; params: Record<string, number> }[];
    wires: { from: string; to: string }[];
    /** What should be true as it runs: `lamp on`, `bat charging`, `br.out >= 10`. */
    checks: string[];
}

/** How many steps Undo can go back. */
const HISTORY_LIMIT = 200;

const CHECK = /^([^. ]+) (on|off|charging)$|^([^. ]+)\.[^ ]+ (=|<|<=|>|>=) \d{1,9}$/;

class Editor {
    catalog = $state.raw<CatalogInfo>();
    nodes = $state.raw<PartNode[]>([]);
    edges = $state.raw<Edge[]>([]);
    private checks = $state.raw<string[]>([]);

    specs = $derived(new Map((this.catalog?.parts ?? []).map((p) => [p.kind, p])));
    selected = $derived(this.nodes.find((n) => n.selected));
    /** Parts opened without a saved position, to be laid out once drawn. */
    unplaced = $state.raw(new Set<string>());

    circuit: CircuitData = $derived({
        parts: this.nodes.map((n) => ({ id: n.id, kind: n.data.kind, params: n.data.params })),
        wires: this.edges.map((e) => ({
            from: `${e.source}.${e.sourceHandle}`,
            to: `${e.target}.${e.targetHandle}`,
        })),
        checks: this.checks.filter((c) => this.nodes.some((n) => n.id === checkedPart(c))),
    });

    /** Changes only when the circuit does, not when parts are moved or selected. */
    circuitKey = $derived(JSON.stringify(this.circuit));

    // Undo steps are snapshots of the canvas as JSON, so comparing them is cheap.
    private past: string[] = [];
    private future: string[] = [];
    private current = this.snapshot();
    canUndo = $state(false);
    canRedo = $state(false);

    spec(kind: string): PartInfo | undefined {
        return this.specs.get(kind);
    }

    /** The part's name, numbered from the second of its kind: "Ceiling Light 2". */
    label(id: string, kind: string): string {
        const name = this.spec(kind)?.name ?? kind;
        const number = id.slice(kind.length);
        return number ? `${name} ${number}` : name;
    }

    addPart(kind: string, position: XYPosition) {
        const spec = this.spec(kind);
        if (!spec) return;
        const params = Object.fromEntries(
            Object.entries(spec.params).map(([name, param]) => [name, initialValue(param)]),
        );
        const node: PartNode = {
            id: this.freeId(kind),
            type: 'part',
            position,
            data: { kind, params },
            selected: true,
        };
        this.nodes = [...this.nodes.map((n) => ({ ...n, selected: false })), node];
    }

    select(id: string) {
        this.nodes = this.nodes.map((n) => ({ ...n, selected: n.id === id }));
    }

    clear() {
        this.unplaced = new Set();
        this.nodes = [];
        this.edges = [];
        this.checks = [];
        this.resetHistory();
    }

    /** Replaces everything on the canvas, e.g. with a circuit from a file. */
    replace(circuit: CircuitData, layout: Record<string, [number, number]>) {
        this.unplaced = new Set(circuit.parts.filter((p) => !layout[p.id]).map((p) => p.id));
        this.nodes = circuit.parts.map((part, i) => {
            const [x, y] = layout[part.id] ?? [(i % 6) * 220, Math.floor(i / 6) * 176];
            return {
                id: part.id,
                type: 'part',
                position: { x, y },
                data: { kind: part.kind, params: part.params },
            };
        });
        this.edges = circuit.wires.map(({ from, to }) => {
            const [source, sourceHandle] = split(from);
            const [target, targetHandle] = split(to);
            return {
                id: `${from}->${to}`,
                type: 'power',
                source,
                sourceHandle,
                target,
                targetHandle,
            };
        });
        this.checks = [...new Set(circuit.checks)];
        this.resetHistory();
    }

    /** Records the canvas as an undo step if it changed since the last one. */
    checkpoint() {
        // Checks go with the part they're about.
        this.checks = this.circuit.checks;
        const next = this.snapshot();
        if (next === this.current) return;
        this.past.push(this.current);
        if (this.past.length > HISTORY_LIMIT) this.past.shift();
        this.future = [];
        this.current = next;
        this.updateHistoryFlags();
    }

    undo() {
        const previous = this.past.pop();
        if (previous === undefined) return;
        this.future.push(this.current);
        this.restore(previous);
    }

    redo() {
        const next = this.future.pop();
        if (next === undefined) return;
        this.past.push(this.current);
        this.restore(next);
    }

    private resetHistory() {
        this.past = [];
        this.future = [];
        this.current = this.snapshot();
        this.updateHistoryFlags();
    }

    private restore(snapshot: string) {
        const { nodes, edges, checks } = JSON.parse(snapshot);
        this.nodes = nodes;
        this.edges = edges;
        this.checks = checks;
        this.current = snapshot;
        this.updateHistoryFlags();
    }

    private updateHistoryFlags() {
        this.canUndo = this.past.length > 0;
        this.canRedo = this.future.length > 0;
    }

    private snapshot(): string {
        return JSON.stringify({
            nodes: this.nodes.map(({ id, type, position, data }) => ({ id, type, position, data })),
            edges: this.edges.map(({ id, type, source, sourceHandle, target, targetHandle }) => ({
                id,
                type,
                source,
                sourceHandle,
                target,
                targetHandle,
            })),
            checks: this.checks,
        });
    }

    /** Moves parts to new positions, as one undo step if `undoable`. */
    moveParts(positions: Record<string, [number, number]>, undoable = true) {
        this.nodes = this.nodes.map((n) => {
            const at = positions[n.id];
            return at ? { ...n, position: { x: at[0], y: at[1] } } : n;
        });
        if (undoable) this.checkpoint();
        else this.current = this.snapshot();
    }

    setParam(id: string, name: string, value: number) {
        this.nodes = this.nodes.map((n) =>
            n.id === id
                ? { ...n, data: { ...n.data, params: { ...n.data.params, [name]: value } } }
                : n,
        );
    }

    addCheck(check: string) {
        if (!this.checks.includes(check)) this.checks = [...this.checks, check];
    }

    removeCheck(index: number) {
        this.checks = this.checks.filter((_, i) => i !== index);
    }

    /** Returns false, and changes nothing, if `text` isn't a check on a part in the circuit. */
    replaceCheck(index: number, text: string): boolean {
        const check = text.trim().replace(/\s+/g, ' ');
        const part = checkedPart(check);
        if (this.checks.includes(check) || !this.nodes.some((n) => n.id === part)) return false;
        this.checks = this.checks.map((c, i) => (i === index ? check : c));
        return true;
    }

    /** Each port takes one wire, and a part can't be wired to itself. */
    canConnect(connection: Edge | Connection): boolean {
        const { source, target, sourceHandle, targetHandle } = connection;
        return (
            source !== target &&
            !this.edges.some(
                (e) =>
                    (e.source === source && e.sourceHandle === sourceHandle) ||
                    (e.target === target && e.targetHandle === targetHandle),
            )
        );
    }

    private freeId(kind: string): string {
        const taken = new Set(this.nodes.map((n) => n.id));
        if (!taken.has(kind)) return kind;
        let n = 2;
        while (taken.has(`${kind}${n}`)) n++;
        return `${kind}${n}`;
    }
}

/** The part a check is about, if it's written correctly. */
function checkedPart(check: string): string | undefined {
    const match = CHECK.exec(check);
    return match?.[1] ?? match?.[3];
}

/** Splits `part.port` at the first dot; part ids can't contain one. */
function split(port: string): [string, string] {
    const dot = port.indexOf('.');
    return [port.slice(0, dot), port.slice(dot + 1)];
}

export const editor = new Editor();
