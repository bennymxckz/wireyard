import type { DocumentData } from '../lib/document.svelte';
import type { Theme } from '../lib/settings.svelte';
import type { OpenedFile } from './desktop';
import init, {
    arrange,
    catalog,
    Engine,
    examples,
    guide,
    readCode,
    readFile,
    writeCode,
    writeFile,
} from './engine/wireyard_web';

export const desktop = false;

const engine = init().then(() => new Engine());

/** Runs one of the desktop app's commands in the page. */
export async function invoke<T>(command: string, args: Record<string, any> = {}): Promise<T> {
    const open = await engine;
    switch (command) {
        case 'catalog':
            return catalog();
        case 'load':
            return open.load(args.circuit, args.revision, args.fresh) as T;
        case 'step':
            return open.step(args.ticks) as T;
        case 'settle':
            return open.settle() as T;
        case 'press':
            return open.press(args.part) as T;
        case 'flip':
            return open.flip(args.part) as T;
        case 'arrange':
            return arrange(args.circuit, args.positions, args.sizes, args.all);
        case 'guide':
            return guide(args.circuit, args.size);
        case 'examples':
            return examples(args.size);
        case 'share_circuit':
            return writeCode(args.document) as T;
        case 'open_code':
            return readCode(args.code);
        default:
            throw new Error(`${command} only works in the desktop app`);
    }
}

export async function openFile(): Promise<OpenedFile | undefined> {
    const input = document.createElement('input');
    input.type = 'file';
    input.accept = '.wyc';
    const file = await new Promise<File | undefined>((resolve) => {
        input.onchange = () => resolve(input.files?.[0]);
        input.oncancel = () => resolve(undefined);
        input.click();
    });
    if (!file) return;
    await engine;
    return { path: file.name, data: readFile(await file.text()) };
}

/** Downloads the circuit, since a page can't write to the file it opened. */
export async function saveFile(
    data: DocumentData,
    path: string | null,
    title: string,
): Promise<string | undefined> {
    await engine;
    const name = path ?? `${title}.wyc`;
    const link = document.createElement('a');
    link.href = URL.createObjectURL(new Blob([writeFile(data)], { type: 'application/toml' }));
    link.download = name;
    link.click();
    URL.revokeObjectURL(link.href);
    return name;
}

export async function confirmDiscard(question: string): Promise<boolean> {
    return confirm(question);
}

export async function showError(_title: string, text: string) {
    alert(text);
}

export const showNotice = showError;

export function setTitle(title: string) {
    document.title = title;
}

/** The browser draws its own window. */
export function setTheme(_theme: Theme) {}

export function guardClose(dirty: () => boolean, _discardChanges: () => Promise<boolean>) {
    const ask = (event: BeforeUnloadEvent) => {
        if (dirty()) event.preventDefault();
    };
    addEventListener('beforeunload', ask);
    return () => removeEventListener('beforeunload', ask);
}
