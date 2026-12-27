import { circuitDocument } from './document.svelte';
import { editor } from './editor.svelte';
import { examples } from './examples.svelte';
import { phone } from './screen.svelte';
import { settings } from './settings.svelte';
import { sim } from './sim.svelte';

export interface Step {
    title: string;
    text: () => string;
    /** CSS selectors for what to light up. The first is what the step is about. */
    marks?: () => string[];
    /** Whether to draw an arrow from the first mark to the second. */
    joined?: boolean;
    /** A CSS selector for what else to keep in the light. */
    lit?: () => string;
    /** Whether `lit` is only half in the light, behind the marks. */
    faint?: boolean;
    /** Whether something is dragged onto the canvas. */
    drops?: boolean;
    /** Whether the walkthrough's own circuit is opened for this step. */
    opens?: boolean;
    /** Whether the user has done what was asked. Steps without this only explain something. */
    done?: () => boolean;
    /** Does it for the user. `add` puts a new part on the canvas and returns its id. */
    help?: (add: (kind: string) => string) => void;
}

/** The example that the later steps are about. */
const CIRCUIT = 'Turret and light';

function find(kind: string) {
    return editor.nodes.find((n) => n.data.kind === kind);
}

function param(kind: string, name: string): number | undefined {
    return find(kind)?.data.params[name];
}

function anchor(name: string): string {
    return `[data-tour="${name}"]`;
}

function partMark(kind: string): string {
    return `main [data-id="${find(kind)?.id}"]`;
}

function portMark(kind: string, port: string): string {
    return `${partMark(kind)} [data-handleid="${port}"]`;
}

const ALL_PARTS = 'main .svelte-flow__node';

/** A step that adds a part from the list. */
function adding(kind: string): Partial<Step> {
    return {
        marks: () => [anchor(`part-${kind}`)],
        drops: true,
        done: () => !!find(kind),
        help: (add) => add(kind),
    };
}

/** A step that selects a part, then changes one of its settings. */
function setting(kind: string, name: string, value: number, select: string, change: string) {
    const selected = () => editor.selected?.data.kind === kind;
    return {
        text: () => (selected() ? change : select),
        marks: () => [selected() ? anchor(`setting-${name}`) : partMark(kind)],
        lit: () => ALL_PARTS,
        faint: true,
        done: () => param(kind, name) === value,
        help: (add: (kind: string) => string) => {
            const id = find(kind)?.id ?? add(kind);
            editor.select(id);
            editor.setParam(id, name, value);
        },
    };
}

const steps: Step[] = [
    {
        title: 'Add a solar panel',
        text: () => 'Drag it onto the canvas, or click it. In full sun it makes 20 rW of power.',
        ...adding('solar_panel'),
    },
    {
        title: 'Add a light',
        text: () => 'Drag it in next to the panel, or click it. It needs 2 rW to turn on.',
        ...adding('ceiling_light'),
    },
    {
        title: 'Connect them',
        text: () => 'Drag from the panel’s “out” dot to the light’s “in” dot.',
        marks: () => [portMark('solar_panel', 'out'), portMark('ceiling_light', 'in')],
        joined: true,
        lit: () => `${partMark('solar_panel')}, ${partMark('ceiling_light')}`,
        done: () =>
            editor.edges.some(
                ({ source, target }) =>
                    source === find('solar_panel')?.id && target === find('ceiling_light')?.id,
            ),
        help: (add) => {
            const panel = find('solar_panel')?.id ?? add('solar_panel');
            const light = find('ceiling_light')?.id ?? add('ceiling_light');
            editor.apply([{ do: 'connect', from: `${panel}.out`, to: `${light}.in` }]);
        },
    },
    {
        title: 'The light is on. Now make it night',
        ...setting(
            'solar_panel',
            'output',
            0,
            'Click the panel to see its settings.',
            'Set “output” to 0, which is what it makes without sun.',
        ),
    },
    {
        title: 'The light went out',
        text: () => 'Nothing here stores power. Next is a circuit with a battery.',
        marks: () => [partMark('ceiling_light')],
        lit: () => ALL_PARTS,
        faint: true,
    },
    {
        title: 'Make it night again',
        opens: true,
        ...setting(
            'solar_panel',
            'output',
            0,
            'The panel charges the battery, and the battery runs the rest. Click the panel.',
            'Set “output” to 0 again.',
        ),
    },
    {
        title: 'Everything stays on',
        text: () =>
            'The battery has taken over. The branch sends 2 rW to the light and the rest to the turret.',
        marks: () => [partMark('branch')],
        lit: () => ALL_PARTS,
        faint: true,
    },
    {
        title: 'Now break it',
        ...setting(
            'branch',
            'amount',
            10,
            'Click the branch.',
            'Set “amount” to 10, so the light takes more than it needs.',
        ),
    },
    {
        title: 'The turret turned off',
        text: () =>
            'It needs 10 rW and gets 5. Warnings shows you problems like this. Click Undo until the branch is back to 2.',
        marks: () => [anchor('undo'), anchor('warnings')],
        lit: () => partMark('auto_turret'),
        done: () => param('branch', 'amount') === 2,
        help: (add) => editor.setParam(find('branch')?.id ?? add('branch'), 'amount', 2),
    },
    {
        title: 'Speed up time',
        text: () => 'Click this to run the battery down faster. You can also pause and step.',
        marks: () => [anchor('speed')],
        lit: () => partMark('small_battery'),
        done: () => sim.speed > 1,
        help: () => (sim.speed = 2),
    },
    {
        title: 'Build it in game',
        text: () => 'This gives you the steps: what to bring, what to place and what to connect.',
        marks: () => [anchor('build-guide')],
    },
    {
        title: 'That’s it',
        text: () => 'Examples has more circuits to open and change. Or carry on with this one.',
        marks: () => [anchor('examples')],
    },
];

const phoneSteps: Step[] = [
    {
        title: 'Follow the power',
        text: () =>
            'The panel charges a battery, which runs a light and a turret. The numbers are power, in rW.',
        opens: true,
        lit: () => ALL_PARTS,
    },
    {
        title: 'Look around',
        text: () => 'Drag to move and pinch to zoom. Some parts have a button to try them out.',
        lit: () => 'main',
    },
    {
        title: 'Build it in game',
        text: () => 'This gives you the steps: what to bring, what to place and what to connect.',
        marks: () => [anchor('build-guide')],
    },
    {
        title: 'That’s it',
        text: () =>
            'Examples has more circuits to look at. To make your own, open Wireyard on a computer.',
        marks: () => [anchor('examples')],
    },
];

/** The walkthrough for people new to Wireyard. */
class Tour {
    /** Whether it's being offered. */
    offered = $state(false);
    steps = $state.raw<Step[]>([]);
    index = $state(0);
    step = $derived<Step | undefined>(this.steps[this.index]);
    private opening = $state<number>();
    /** Whether the user has opened something else in the meantime. */
    left = $derived(this.opening !== undefined && this.opening !== editor.openings);

    /** The circuit it ends up with. */
    example = $derived(examples.all.find((e) => e.name === CIRCUIT));

    async offer() {
        await examples.load();
        this.offered = true;
    }

    decline() {
        this.offered = false;
        settings.tourOffered = true;
    }

    async start() {
        this.decline();
        this.stop();
        await examples.load();
        const first = phone.current ? phoneSteps : steps;
        const ready = first[0].opens
            ? await circuitDocument.openExample(this.example!)
            : await circuitDocument.newCircuit();
        if (!ready) return;
        this.index = 0;
        this.steps = first;
        this.opening = editor.openings;
    }

    async next() {
        const next = this.steps[this.index + 1];
        if (!next) return this.stop();
        if (next.opens) {
            this.opening = undefined;
            // Only the parts it asked for are thrown away without asking.
            if (editor.nodes.length <= 2) circuitDocument.markSaved();
            const opened = await circuitDocument.openExample(this.example!);
            this.opening = editor.openings;
            if (!opened) return;
        }
        this.index++;
    }

    stop() {
        this.steps = [];
        this.opening = undefined;
    }
}

export const tour = new Tour();
