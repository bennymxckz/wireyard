export const nodeStyles = [
    { id: 'badge', name: 'Badge', note: 'Picture raised above the node' },
    { id: 'card', name: 'Card', note: 'Picture across the top, tallest' },
    { id: 'tile', name: 'Tile', note: 'Picture on the left, compact' },
    { id: 'backdrop', name: 'Backdrop', note: 'Picture faded behind the text' },
] as const;

export type NodeStyle = (typeof nodeStyles)[number]['id'];

interface Stored {
    nodeStyle: NodeStyle;
}

const KEY = 'wireyard.settings';
const defaults: Stored = { nodeStyle: 'badge' };

function load(): Stored {
    try {
        const stored = JSON.parse(localStorage.getItem(KEY) ?? '{}');
        const nodeStyle = nodeStyles.some((s) => s.id === stored.nodeStyle)
            ? stored.nodeStyle
            : defaults.nodeStyle;
        return { nodeStyle };
    } catch {
        return defaults;
    }
}

class Settings {
    #stored = $state(load());
    open = $state(false);

    get nodeStyle() {
        return this.#stored.nodeStyle;
    }

    set nodeStyle(style: NodeStyle) {
        this.#stored.nodeStyle = style;
        localStorage.setItem(KEY, JSON.stringify(this.#stored));
    }
}

export const settings = new Settings();
