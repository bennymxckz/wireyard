import { desktop } from '$platform';
import { MediaQuery } from 'svelte/reactivity';
import type { IconName } from './icons';

export const themes = [
    { id: 'system', name: 'System' },
    { id: 'light', name: 'Light' },
    { id: 'dark', name: 'Dark' },
] as const;

export type Theme = (typeof themes)[number]['id'];

export const nodeStyles = [
    { id: 'badge', name: 'Badge', note: 'Picture on top' },
    { id: 'card', name: 'Card', note: 'Tallest' },
    { id: 'tile', name: 'Tile', note: 'Shortest' },
    { id: 'backdrop', name: 'Backdrop', note: 'Picture behind' },
] as const;

export type NodeStyle = (typeof nodeStyles)[number]['id'];

interface SettingsPage {
    id: 'appearance' | 'mcp' | 'updates';
    name: string;
    icon: IconName;
}

const desktopPages: SettingsPage[] = [
    { id: 'mcp', name: 'MCP', icon: 'plug' },
    { id: 'updates', name: 'Updates', icon: 'download' },
];

export const settingsPages: SettingsPage[] = [
    { id: 'appearance', name: 'Appearance', icon: 'theme' },
    ...(desktop ? desktopPages : []),
];

interface Stored {
    theme: Theme;
    nodeStyle: NodeStyle;
    checkUpdates: boolean;
    /** Whether the walkthrough has been offered. */
    tourOffered: boolean;
}

const KEY = 'wireyard.settings';
const defaults: Stored = {
    theme: 'system',
    nodeStyle: 'badge',
    checkUpdates: true,
    tourOffered: false,
};

function load(): Stored {
    try {
        const saved = localStorage.getItem(KEY);
        if (!saved) return defaults;
        const stored = JSON.parse(saved);
        const theme = themes.some((t) => t.id === stored.theme) ? stored.theme : defaults.theme;
        const nodeStyle = nodeStyles.some((s) => s.id === stored.nodeStyle)
            ? stored.nodeStyle
            : defaults.nodeStyle;
        return {
            theme,
            nodeStyle,
            checkUpdates: stored.checkUpdates !== false,
            // Settings from before there was a walkthrough belong to someone who knows their way.
            tourOffered: stored.tourOffered !== false,
        };
    } catch {
        return defaults;
    }
}

class Settings {
    #stored = $state(load());
    #systemLight = new MediaQuery('(prefers-color-scheme: light)');
    open = $state(false);
    page = $state<SettingsPage['id']>('appearance');

    get theme() {
        return this.#stored.theme;
    }

    set theme(theme: Theme) {
        this.#stored.theme = theme;
        this.#save();
    }

    /** The theme to draw, with `system` resolved. */
    get colours(): 'light' | 'dark' {
        if (this.theme !== 'system') return this.theme;
        return this.#systemLight.current ? 'light' : 'dark';
    }

    get nodeStyle() {
        return this.#stored.nodeStyle;
    }

    set nodeStyle(style: NodeStyle) {
        this.#stored.nodeStyle = style;
        this.#save();
    }

    get checkUpdates() {
        return this.#stored.checkUpdates;
    }

    set checkUpdates(check: boolean) {
        this.#stored.checkUpdates = check;
        this.#save();
    }

    get tourOffered() {
        return this.#stored.tourOffered;
    }

    set tourOffered(offered: boolean) {
        this.#stored.tourOffered = offered;
        this.#save();
    }

    #save() {
        localStorage.setItem(KEY, JSON.stringify(this.#stored));
    }
}

export const settings = new Settings();
