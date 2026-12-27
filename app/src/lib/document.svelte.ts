import * as platform from '$platform';
import { editor, type CircuitData } from './editor.svelte';
import { settings } from './settings.svelte';
import { findCode, link } from './share';

/** What a `.wyc` file holds, as the backend sends and receives it. */
export interface DocumentData {
    name: string | null;
    circuit: CircuitData;
    layout: Record<string, [number, number]>;
}

export interface OpenedDocument extends DocumentData {
    /** Wires and checks left out because their ports are no longer in the rules. */
    dropped: string[];
}

class CircuitDocument {
    path = $state<string | null>(null);
    private name = $state<string | null>(null);
    private saved = $state('');

    title = $derived(
        this.path
            ?.split(/[\\/]/)
            .pop()
            ?.replace(/\.wyc$/, '') ??
            this.name ??
            'Untitled circuit',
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

    /** Returns whether the user went ahead. */
    async newCircuit(): Promise<boolean> {
        if (!(await this.discardChanges())) return false;
        editor.clear();
        this.path = null;
        this.name = null;
        this.markSaved();
        showInAddress();
        return true;
    }

    async open() {
        if (!(await this.discardChanges())) return;
        try {
            const file = await platform.openFile();
            if (!file) return;
            showInAddress();
            await this.show(file.data, file.path);
        } catch (e) {
            await platform.showError('Open circuit', `Couldn't open the circuit.\n\n${e}`);
        }
    }

    /** Copies a link that opens the circuit in a browser. Returns whether it worked. */
    async share(): Promise<boolean> {
        const name = this.path ? this.title : this.name;
        try {
            const code = await platform.invoke<string>('share_circuit', {
                document: { ...this.data, name },
            });
            await navigator.clipboard.writeText(link(code));
            return true;
        } catch (e) {
            await platform.showError('Share circuit', `Couldn't copy a link.\n\n${e}`);
            return false;
        }
    }

    /** Opens a copy of an example. Returns whether the user went ahead. */
    async openExample({ name, circuit, layout }: DocumentData): Promise<boolean> {
        if (!(await this.discardChanges())) return false;
        showInAddress();
        await this.show({ name, circuit, layout, dropped: [] }, null);
        return true;
    }

    async openShared(code: string) {
        if (!(await this.discardChanges())) return;
        try {
            const opened = await platform.invoke<OpenedDocument>('open_code', { code });
            showInAddress(code);
            await this.show(opened, null);
        } catch (e) {
            await platform.showError('Open circuit', `Couldn't open the circuit.\n\n${e}`);
        }
    }

    /** Returns whether the circuit was saved. */
    async save(as = false): Promise<boolean> {
        // The name can come from someone else's link, so it may not be a valid file name.
        const fileName = this.title.replace(/[\\/:*?"<>|]/g, '-');
        try {
            const path = await platform.saveFile(this.data, as ? null : this.path, fileName);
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

    private async show(data: OpenedDocument, path: string | null) {
        editor.replace(data.circuit, data.layout);
        this.path = path;
        this.name = data.name;
        this.markSaved();
        if (data.dropped.length) {
            this.saved = '';
            await platform.showNotice(
                'Open circuit',
                `This circuit uses ports that its parts don't have in game, so these were removed:\n\n${data.dropped.join('\n')}`,
            );
        }
    }

    /** Takes the circuit as it is now to be the one in the file. */
    markSaved() {
        this.saved = JSON.stringify(this.data);
    }
}

export const circuitDocument = new CircuitDocument();

/** Keeps the page's address on the open circuit, so reloading doesn't bring back an older one. */
function showInAddress(code?: string) {
    if (platform.desktop) return;
    history.replaceState(null, '', code ? `#c=${code}` : location.pathname);
}

/** Opens the circuit in the page's address. Returns whether there is one. */
export function openLink(): boolean {
    const code = findCode(location.hash);
    if (code) circuitDocument.openShared(code);
    return !!code;
}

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
