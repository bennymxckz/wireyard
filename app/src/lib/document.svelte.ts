import * as platform from '$platform';
import { editor, type CircuitData } from './editor.svelte';
import { settings } from './settings.svelte';

/** What a `.wyc` file holds, as the backend sends and receives it. */
export interface DocumentData {
    name: string | null;
    circuit: CircuitData;
    layout: Record<string, [number, number]>;
}

class CircuitDocument {
    path = $state<string | null>(null);
    private name = $state<string | null>(null);
    private saved = $state('');

    title = $derived(
        this.path
            ?.split(/[\\/]/)
            .pop()
            ?.replace(/\.wyc$/, '') ?? 'Untitled circuit',
    );

    data: DocumentData = $derived({
        name: this.name,
        circuit: editor.circuit,
        layout: Object.fromEntries(
            editor.nodes.map((n) => [n.id, [Math.round(n.position.x), Math.round(n.position.y)]]),
        ),
    });

    dirty = $derived(JSON.stringify(this.data) !== this.saved);

    constructor() {
        this.markSaved();
    }

    async newCircuit() {
        if (!(await this.discardChanges())) return;
        editor.clear();
        this.path = null;
        this.name = null;
        this.markSaved();
    }

    async open() {
        if (!(await this.discardChanges())) return;
        try {
            const file = await platform.openFile();
            if (!file) return;
            editor.replace(file.data.circuit, file.data.layout);
            this.path = file.path;
            this.name = file.data.name;
            this.markSaved();
        } catch (e) {
            await platform.showError('Open circuit', `Couldn't open the circuit.\n\n${e}`);
        }
    }

    /** Returns whether the circuit was saved. */
    async save(as = false): Promise<boolean> {
        try {
            const path = await platform.saveFile(this.data, as ? null : this.path, this.title);
            if (!path) return false;
            this.path = path;
        } catch (e) {
            await platform.showError('Save circuit', `Couldn't save the circuit.\n\n${e}`);
            return false;
        }
        this.markSaved();
        return true;
    }

    /** Asks before throwing away unsaved work. Returns whether to go ahead. */
    async discardChanges(): Promise<boolean> {
        if (!this.dirty) return true;
        return platform.confirmDiscard(`${this.title} has unsaved changes. Discard them?`);
    }

    private markSaved() {
        this.saved = JSON.stringify(this.data);
    }
}

export const circuitDocument = new CircuitDocument();

/** Keeps the window's title and theme current, and asks before closing with unsaved changes. */
export function watchWindow() {
    $effect(() => {
        const marker = circuitDocument.dirty ? ' •' : '';
        platform.setTitle(`${circuitDocument.title}${marker} - Wireyard`);
    });
    $effect(() => platform.setTheme(settings.theme));
    $effect(() =>
        platform.guardClose(
            () => circuitDocument.dirty,
            () => circuitDocument.discardChanges(),
        ),
    );
}
