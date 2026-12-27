import type { DocumentData } from '../lib/document.svelte';
import type { Theme } from '../lib/settings.svelte';
import type { OpenedFile } from './desktop';
import init, {
    arrange,
    catalog,
    Engine,
    examples,
    guide,
    make_room,
    readCode,
    readFile,
    writeCode,
    writeFile,
} from './engine/wireyard_web';

export const desktop = false;

const engines = init().then(() => ({ open: new Engine(), example: new Engine() }));

/** Runs one of the desktop app's commands in the page. */
export async function invoke<T>(command: string, args: Record<string, any> = {}): Promise<T> {
    const { open, example } = await engines;
    const engine = args.example ? example : open;
    switch (command) {
        case 'catalog':
            return catalog();
        case 'load':
            return engine.load(args.circuit, args.revision, args.fresh) as T;
        case 'step':
            return engine.step(args.ticks) as T;
        case 'settle':
            return engine.settle() as T;
        case 'press':
            return engine.press(args.part) as T;
        case 'flip':
            return engine.flip(args.part) as T;
        case 'arrange':
            return arrange(args.circuit, args.positions, args.sizes, args.all);
        case 'make_room':
            return make_room(args.circuit, args.positions, args.before, args.after);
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
    await engines;
    return { path: file.name, data: readFile(await file.text()) };
}

/** Downloads the circuit, since a page can't write to the file it opened. */
export async function saveFile(
    data: DocumentData,
    path: string | null,
    title: string,
): Promise<string | undefined> {
    await engines;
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
