import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { ask, message, open, save } from '@tauri-apps/plugin-dialog';
import { editor, type CircuitData } from './editor.svelte';
import { settings } from './settings.svelte';

/** What a `.wyc` file holds, as the backend sends and receives it. */
export interface DocumentData {
    name: string | null;
    circuit: CircuitData;
    layout: Record<string, [number, number]>;
}

const filters = [{ name: 'Wireyard circuit', extensions: ['wyc'] }];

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
        const path = await open({ filters });
        if (typeof path !== 'string') return;
        try {
            const data = await invoke<DocumentData>('open_circuit', { path });
            editor.replace(data.circuit, data.layout);
            this.path = path;
            this.name = data.name;
            this.markSaved();
        } catch (e) {
            await ask(`Couldn't open the circuit.\n\n${e}`, {
                title: 'Open circuit',
                kind: 'error',
                okLabel: 'OK',
                cancelLabel: 'Close',
            });
        }
    }

    /** Returns whether the circuit was saved. */
    async save(as = false): Promise<boolean> {
        let path = as ? null : this.path;
        if (!path) {
            path = await save({ filters, defaultPath: `${this.title}.wyc` });
            if (!path) return false;
            if (!path.endsWith('.wyc')) path += '.wyc';
        }
        try {
            await invoke('save_circuit', { path, document: this.data });
        } catch (e) {
            await ask(`Couldn't save the circuit.\n\n${e}`, {
                title: 'Save circuit',
                kind: 'error',
                okLabel: 'OK',
                cancelLabel: 'Close',
            });
            return false;
        }
        this.path = path;
        this.markSaved();
        return true;
    }

    /** Asks before throwing away unsaved work. Returns whether to go ahead. */
    async discardChanges(): Promise<boolean> {
        if (!this.dirty) return true;
        return ask(`${this.title} has unsaved changes. Discard them?`, {
            title: 'Unsaved changes',
            kind: 'warning',
            okLabel: 'Discard',
            cancelLabel: 'Keep editing',
        });
    }

    private markSaved() {
        this.saved = JSON.stringify(this.data);
    }
}

export const circuitDocument = new CircuitDocument();

/** Keeps the window's title and theme current, and asks before closing with unsaved changes. */
export function watchWindow() {
    const window = getCurrentWindow();
    $effect(() => {
        const marker = circuitDocument.dirty ? ' •' : '';
        window.setTitle(`${circuitDocument.title}${marker} - Wireyard`);
    });
    // The title bar is drawn by the system, which follows its own theme when this is null.
    $effect(() => {
        window.setTheme(settings.theme === 'system' ? null : settings.theme);
    });
    $effect(() => {
        const unlisten = window.onCloseRequested(async (event) => {
            if (!(await circuitDocument.discardChanges())) event.preventDefault();
        });
        return () => void unlisten.then((stop) => stop());
    });
}
