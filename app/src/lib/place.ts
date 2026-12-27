import type { useSvelteFlow, XYPosition } from '@xyflow/svelte';
import { editor } from './editor.svelte';

type Flow = Pick<
    ReturnType<typeof useSvelteFlow>,
    'getZoom' | 'flowToScreenPosition' | 'screenToFlowPosition' | 'setCenter'
>;

/** Room for a part in any design. */
const WIDTH = 240;
const HEIGHT = 180;
const GAP = 72;

/** Adds a part in the middle of the canvas, or to the right of what's already there. */
export function placeInView(flow: Flow, kind: string) {
    const canvas = document.querySelector('main .svelte-flow')!.getBoundingClientRect();
    const middle = flow.screenToFlowPosition({
        x: canvas.left + canvas.width / 2,
        y: canvas.top + canvas.height / 2,
    });
    const at = { x: middle.x - 86, y: middle.y - 50 };
    for (let taken = partAt(at); taken; taken = partAt(at)) {
        at.x = taken.position.x + (taken.measured?.width ?? WIDTH) + GAP;
    }
    editor.addPart(kind, at);

    const right = flow.flowToScreenPosition({ x: at.x + WIDTH, y: at.y }).x;
    if (right > canvas.right) {
        // The default zooms out on the way, and would stay there if another part is added.
        const options = { zoom: flow.getZoom(), duration: 300, interpolate: 'linear' } as const;
        flow.setCenter(at.x + WIDTH / 2, middle.y, options);
    }
}

/** A part in the way of a new one. */
function partAt({ x, y }: XYPosition) {
    return editor.nodes.find(
        ({ position, measured }) =>
            x < position.x + (measured?.width ?? WIDTH) &&
            position.x < x + WIDTH &&
            y < position.y + (measured?.height ?? HEIGHT) &&
            position.y < y + HEIGHT,
    );
}
