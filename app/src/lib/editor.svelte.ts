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

/** One change by an AI tool. The backend has already checked it. */
export type Edit =
    | { do: 'add'; id: string; type: string; params: Record<string, number> }
    | { do: 'remove'; part: string }
    | { do: 'connect'; from: string; to: string }
    | { do: 'disconnect'; from: string }
    | { do: 'set'; part: string; param: string; value: number }
    | { do: 'add_check' | 'remove_check'; check: string };

interface Step {
    /** The canvas on the other side of the change, as JSON so comparing is cheap. */
    snapshot: string;
    /** What the change was, if it wasn't made by the user. */
    label?: string;
    /** The value still being typed, as `part.param`. */
    typing?: string;
}

/** The label of the step that moves parts apart to fit their design. */
export const MADE_ROOM = 'Made room for parts';

/** How many steps Undo can go back. */
const HISTORY_LIMIT = 200;

const CHECK = /^([^. ]+) (on|off|charging)$|^([^. ]+)\.[^ ]+ (=|<|<=|>|>=) \d{1,9}$/;

export class Editor {
    catalog = $state.raw<CatalogInfo>();
    nodes = $state.raw<PartNode[]>([]);
    edges = $state.raw<Edge[]>([]);
    private checks = $state.raw<string[]>([]);

    specs = $derived(new Map((this.catalog?.parts ?? []).map((p) => [p.kind, p])));
    selected = $derived(this.nodes.find((n) => n.selected));
    /** Parts added without a position, to be laid out once drawn. */
    unplaced = $state.raw(new Set<string>());
    /** Where arranging last put each part. A part anywhere else was put there by the user. */
    private arranged: Record<string, [number, number]> = {};
    /** Set to arrange the circuit once it's drawn, as an undo step with this label. */
    rearrange = $state<string>();
    /** Set when a circuit has been opened and the canvas should show all of it. */
    opened = $state(false);
    /** Counts the circuits opened, so opening the same one again starts it over. */
    openings = $state(0);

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

    private past: Step[] = [];
    private future: Step[] = [];
    private current = this.snapshot();
    canUndo = $state(false);
    canRedo = $state(false);
    undoLabel = $state<string>();
    redoLabel = $state<string>();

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
        this.arranged = {};
        this.nodes = [];
        this.edges = [];
        this.checks = [];
        this.openings++;
        this.resetHistory();
    }

    /** Replaces everything on the canvas, e.g. with a circuit from a file. */
    replace(circuit: CircuitData, layout: Record<string, [number, number]>) {
        this.unplaced = new Set(circuit.parts.filter((p) => !layout[p.id]).map((p) => p.id));
        this.arranged = {};
        this.nodes = circuit.parts.map((part, i) => {
            const [x, y] = layout[part.id] ?? [(i % 6) * 220, Math.floor(i / 6) * 176];
            return {
                id: part.id,
                type: 'part',
                position: { x, y },
                data: { kind: part.kind, params: part.params },
            };
        });
        this.edges = circuit.wires.map(({ from, to }) => wire(from, to));
        this.checks = [...new Set(circuit.checks)];
        this.opened = true;
        this.openings++;
        this.resetHistory();
    }

    /** Records the canvas as an undo step if it changed since the last one. */
    checkpoint(label?: string, typing?: string) {
        // Checks go with the part they're about.
        this.checks = this.circuit.checks;
        const next = this.snapshot();
        if (next === this.current) return;
        const last = this.past.at(-1);
        const madeRoom = label === MADE_ROOM && last?.label === MADE_ROOM;
        if (last && (madeRoom || (typing && last.typing === typing))) {
            // One undo still brings back the user's own layout, or the value before typing.
            if (last.snapshot === next) this.past.pop();
        } else {
            this.past.push({ snapshot: this.current, label, typing });
            if (this.past.length > HISTORY_LIMIT) this.past.shift();
        }
        this.future = [];
        this.current = next;
        this.updateHistoryFlags();
    }

    undo() {
        const step = this.past.pop();
        if (!step) return;
        this.future.push({ snapshot: this.current, label: step.label });
        this.restore(step.snapshot);
    }

    redo() {
        const step = this.future.pop();
        if (!step) return;
        this.past.push({ snapshot: this.current, label: step.label });
        this.restore(step.snapshot);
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
        this.undoLabel = this.past.at(-1)?.label;
        this.redoLabel = this.future.at(-1)?.label;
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

    /** Makes an AI tool's changes as one undo step. */
    apply(edits: Edit[], label: string) {
        this.checkpoint();
        for (const edit of edits) this.applyEdit(edit);
        this.checkpoint(label);
    }

    // An edit may no longer fit, if the user deleted a part just before it
    // arrived. Those are skipped.
    private applyEdit(edit: Edit) {
        switch (edit.do) {
            case 'add':
                if (this.nodes.some((n) => n.id === edit.id)) return;
                this.nodes = [
                    ...this.nodes,
                    {
                        id: edit.id,
                        type: 'part',
                        position: { x: 0, y: 0 },
                        data: { kind: edit.type, params: edit.params },
                    },
                ];
                this.unplaced = new Set([...this.unplaced, edit.id]);
                break;
            case 'remove':
                this.nodes = this.nodes.filter((n) => n.id !== edit.part);
                this.edges = this.edges.filter(
                    (e) => e.source !== edit.part && e.target !== edit.part,
                );
                break;
            case 'connect': {
                const edge = wire(edit.from.trim(), edit.to.trim());
                const ids = this.nodes.map((n) => n.id);
                if (!ids.includes(edge.source) || !ids.includes(edge.target)) return;
                if (this.canConnect(edge)) this.edges = [...this.edges, edge];
                break;
            }
            case 'disconnect': {
                const [source, handle] = splitPort(edit.from.trim());
                this.edges = this.edges.filter(
                    (e) => e.source !== source || e.sourceHandle !== handle,
                );
                break;
            }
            case 'set':
                this.setParam(edit.part, edit.param, edit.value);
                break;
            case 'add_check':
                this.addCheck(tidy(edit.check));
                break;
            case 'remove_check':
                this.checks = this.checks.filter((c) => c !== tidy(edit.check));
                break;
        }
    }

    /** Whether the user chose where any of the parts go. */
    get handmade(): boolean {
        return this.nodes.some(({ id, position }) => {
            const [x, y] = this.arranged[id] ?? [];
            return !this.unplaced.has(id) && (x !== position.x || y !== position.y);
        });
    }

    /** Puts every part where arranging it says to, or with `all` false, only unplaced ones. */
    arrange(positions: Record<string, [number, number]>, all: boolean, label?: string) {
        for (const [id, position] of Object.entries(positions)) {
            if (all || this.unplaced.has(id)) this.arranged[id] = position;
        }
        // More may have been added in the meantime.
        this.unplaced = new Set([...this.unplaced].filter((id) => !(id in positions)));
        this.moveParts(positions, all, label);
    }

    /** Makes room for parts, which leaves a layout the user made as theirs. */
    makeRoom(positions: Record<string, [number, number]>) {
        if (!this.handmade) this.arranged = { ...positions };
        this.moveParts(positions, true, MADE_ROOM);
    }

    /** Moves parts to new positions, as one undo step if `undoable`. */
    private moveParts(
        positions: Record<string, [number, number]>,
        undoable: boolean,
        label?: string,
    ) {
        this.nodes = this.nodes.map((n) => {
            const at = positions[n.id];
            return at ? { ...n, position: { x: at[0], y: at[1] } } : n;
        });
        if (undoable) this.checkpoint(label);
        else this.current = this.snapshot();
    }

    setParam(id: string, name: string, value: number) {
        this.nodes = this.nodes.map((n) =>
            n.id === id
                ? { ...n, data: { ...n.data, params: { ...n.data.params, [name]: value } } }
                : n,
        );
    }

    /** Sets a value while it's typed. All of it is one undo step, not one for each digit. */
    typeParam(id: string, name: string, value: number) {
        this.checkpoint();
        this.setParam(id, name, value);
        this.checkpoint(undefined, `${id}.${name}`);
    }

    doneTyping() {
        const last = this.past.at(-1);
        if (last) last.typing = undefined;
    }

    addCheck(check: string) {
        if (!this.checks.includes(check)) this.checks = [...this.checks, check];
    }

    removeCheck(index: number) {
        this.checks = this.checks.filter((_, i) => i !== index);
    }

    /** Returns false, and changes nothing, if `text` isn't a check on a part in the circuit. */
    replaceCheck(index: number, text: string): boolean {
        const check = tidy(text);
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

function tidy(check: string): string {
    return check.trim().replace(/\s+/g, ' ');
}

/** The part a check is about, if it's written correctly. */
function checkedPart(check: string): string | undefined {
    const match = CHECK.exec(check);
    return match?.[1] ?? match?.[3];
}

/** Splits `part.port` at the first dot; part ids can't contain one. */
export function splitPort(port: string): [string, string] {
    const dot = port.indexOf('.');
    return [port.slice(0, dot), port.slice(dot + 1)];
}

function wire(from: string, to: string): Edge {
    const [source, sourceHandle] = splitPort(from);
    const [target, targetHandle] = splitPort(to);
    return { id: `${from}->${to}`, type: 'power', source, sourceHandle, target, targetHandle };
}

export const editor = new Editor();
