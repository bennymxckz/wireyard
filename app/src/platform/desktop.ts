import { invoke } from '@tauri-apps/api/core';
import { getCurrentWindow } from '@tauri-apps/api/window';
import { ask, open, save } from '@tauri-apps/plugin-dialog';
import type { DocumentData, OpenedDocument } from '../lib/document.svelte';
import type { Theme } from '../lib/settings.svelte';

export { invoke };

/** Whether this is the desktop app, which has an MCP server and updates. */
export const desktop = true;

const filters = [{ name: 'Wireyard circuit', extensions: ['wyc'] }];

export interface OpenedFile {
    path: string;
    data: OpenedDocument;
}

/** Lets the user pick a circuit. Returns nothing if they don't. */
export async function openFile(): Promise<OpenedFile | undefined> {
    const path = await open({ filters });
    if (typeof path !== 'string') return;
    return { path, data: await invoke<OpenedDocument>('open_circuit', { path }) };
}

/**
 * Saves to `path`, or asks where to if there isn't one. Returns the path, or
 * nothing if the user cancelled.
 */
export async function saveFile(
    document: DocumentData,
    path: string | null,
    title: string,
): Promise<string | undefined> {
    if (!path) {
        path = await save({ filters, defaultPath: `${title}.wyc` });
        if (!path) return;
        if (!path.endsWith('.wyc')) path += '.wyc';
    }
    await invoke('save_circuit', { path, document });
    return path;
}

export function confirmDiscard(question: string): Promise<boolean> {
    return ask(question, {
        title: 'Unsaved changes',
        kind: 'warning',
        okLabel: 'Discard',
        cancelLabel: 'Keep editing',
    });
}

export async function showError(title: string, text: string) {
    await ask(text, { title, kind: 'error', okLabel: 'OK', cancelLabel: 'Close' });
}

export async function showNotice(title: string, text: string) {
    await ask(text, { title, kind: 'info', okLabel: 'OK', cancelLabel: 'Close' });
}

export function setTitle(title: string) {
    getCurrentWindow().setTitle(title);
}

/** The title bar is drawn by the system, which follows its own theme when this is null. */
export function setTheme(theme: Theme) {
    getCurrentWindow().setTheme(theme === 'system' ? null : theme);
}

/** Asks before closing with unsaved changes. Returns a function that stops doing so. */
export function guardClose(_dirty: () => boolean, discardChanges: () => Promise<boolean>) {
    const unlisten = getCurrentWindow().onCloseRequested(async (event) => {
        if (!(await discardChanges())) event.preventDefault();
    });
    return () => void unlisten.then((stop) => stop());
}
