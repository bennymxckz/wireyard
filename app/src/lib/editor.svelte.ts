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
}

class Editor {
    catalog = $state.raw<CatalogInfo>();
    nodes = $state.raw<PartNode[]>([]);
    edges = $state.raw<Edge[]>([]);

    specs = $derived(new Map((this.catalog?.parts ?? []).map((p) => [p.kind, p])));
    selected = $derived(this.nodes.find((n) => n.selected));

    circuit: CircuitData = $derived({
        parts: this.nodes.map((n) => ({ id: n.id, kind: n.data.kind, params: n.data.params })),
        wires: this.edges.map((e) => ({
            from: `${e.source}.${e.sourceHandle}`,
            to: `${e.target}.${e.targetHandle}`,
        })),
    });

    /** Changes only when the circuit does, not when parts are moved or selected. */
    circuitKey = $derived(JSON.stringify(this.circuit));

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

    setParam(id: string, name: string, value: number) {
        this.nodes = this.nodes.map((n) =>
            n.id === id
                ? { ...n, data: { ...n.data, params: { ...n.data.params, [name]: value } } }
                : n,
        );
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

export const editor = new Editor();
