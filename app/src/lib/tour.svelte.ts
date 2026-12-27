import { circuitDocument } from './document.svelte';
import { editor } from './editor.svelte';
import { examples } from './examples.svelte';
import { phone } from './screen.svelte';
import { settings } from './settings.svelte';

interface Task {
    done: () => boolean;
    /** Does it for the user. `add` puts a new part on the canvas and returns its id. */
    help: (add: (kind: string) => string) => void;
    /** Shown once it's done. */
    result: string;
    /** CSS selectors for what to point out once it's done. */
    marks?: () => string[];
}

export interface Step {
    title: string;
    text: string;
    task?: Task;
    /** Whether the walkthrough's own circuit is opened for this step. */
    opens?: boolean;
    /** CSS selectors for what to point out. */
    marks?: () => string[];
    /** Whether to draw a line from the first mark to the second. */
    joined?: boolean;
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

/** The part, or once it's selected, the setting. */
function settingMark(kind: string, name: string): string[] {
    return [editor.selected?.data.kind === kind ? anchor(`setting-${name}`) : partMark(kind)];
}

function addTask(kind: string, result: string): Task {
    return { done: () => !!find(kind), help: (add) => add(kind), result };
}

function setTask(
    kind: string,
    name: string,
    value: number,
    done: (value: number) => boolean,
    result: string,
): Task {
    return {
        done: () => done(param(kind, name) ?? NaN),
        help: (add) => {
            const id = find(kind)?.id ?? add(kind);
            editor.select(id);
            editor.setParam(id, name, value);
        },
        result,
    };
}

const steps: Step[] = [
    {
        title: 'Add a solar panel',
        text: 'Every circuit starts with something that makes power. Click Large Solar Panel in the list, or drag it onto the canvas.',
        marks: () => [anchor('part-solar_panel')],
        task: addTask(
            'solar_panel',
            'In full sun it gives 20 rW, the unit Rust measures power in.',
        ),
    },
    {
        title: 'Add a light',
        text: 'Now something to power. Add a Ceiling Light the same way.',
        marks: () => [anchor('part-ceiling_light')],
        task: addTask('ceiling_light', 'It needs 2 rW to turn on, and nothing reaches it yet.'),
    },
    {
        title: 'Connect them',
        text: 'Drag from the dot next to “out” on the panel to the dot next to “in” on the light.',
        marks: () => [portMark('solar_panel', 'out'), portMark('ceiling_light', 'in')],
        joined: true,
        task: {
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
            result: 'The light is on. The number on the wire is the power going through it.',
        },
    },
    {
        title: 'Turn off the sun',
        text: 'Click the panel, then set “output” to 0 on the right. That’s what it gives at night.',
        marks: () => settingMark('solar_panel', 'output'),
        task: setTask(
            'solar_panel',
            'output',
            0,
            (output) => output === 0,
            'The light goes out. To keep it on at night, you need to store power.',
        ),
    },
    {
        title: 'Store power in a battery',
        text: 'Here the panel charges a battery, and the battery runs everything after it. Set the panel’s output to 0 again.',
        opens: true,
        marks: () => settingMark('solar_panel', 'output'),
        task: setTask(
            'solar_panel',
            'output',
            0,
            (output) => output === 0,
            'This time everything stays on, until the battery is empty.',
        ),
    },
    {
        title: 'Share it out with a branch',
        text: 'The battery gives 15 rW. The branch sends 2 rW to the light and the other 13 to the turret, which needs at least 10.',
        marks: () => [partMark('branch')],
    },
    {
        title: 'Break it',
        text: 'Click the branch and set “amount” to 10, so the light takes far more than it needs.',
        marks: () => settingMark('branch', 'amount'),
        task: {
            ...setTask(
                'branch',
                'amount',
                10,
                (amount) => amount > 5,
                'The turret turns off. The check “auto_turret on” fails, and the warning says why.',
            ),
            marks: () => [anchor('checks'), anchor('warnings')],
        },
    },
    {
        title: 'Undo it',
        text: 'Undo takes back one change at a time. Click it until the branch is back to 2.',
        marks: () => [anchor('undo')],
        task: {
            done: () => param('branch', 'amount') === 2,
            help: (add) => {
                const id = find('branch')?.id ?? add('branch');
                editor.setParam(id, 'amount', 2);
            },
            result: 'The turret starts up again after 2 seconds, like it does in game.',
        },
    },
    {
        title: 'Control time',
        text: 'Time runs as fast as it does in game. Pause it, go one tick at a time, or speed it up to watch the battery run down.',
        marks: () => [anchor('time')],
    },
    {
        title: 'Build it in game',
        text: 'The build guide lists what to bring, then goes through what to place, set and connect, one part at a time.',
        marks: () => [anchor('build-guide')],
    },
    {
        title: 'Keep going',
        text: 'Carry on with this circuit, or open one of the examples. Share copies a link to your circuit for a friend.',
        marks: () => [anchor('examples'), anchor('share')],
    },
];

const phoneSteps: Step[] = [
    {
        title: 'Follow the power',
        text: 'The panel charges a battery, which runs a light and a turret. The numbers on the wires are power in rW, the unit Rust uses.',
        opens: true,
    },
    {
        title: 'Look around',
        text: 'Drag to move and pinch to zoom. Parts such as switches and turrets have a button to try them out.',
    },
    {
        title: 'Build it in game',
        text: 'The build guide lists what to bring, then goes through what to place, set and connect, one part at a time.',
        marks: () => [anchor('build-guide')],
    },
    {
        title: 'Keep going',
        text: 'The examples have more circuits to look at. To make your own, open Wireyard on a computer.',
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

    back() {
        this.index--;
    }

    stop() {
        this.steps = [];
        this.opening = undefined;
    }
}

export const tour = new Tour();
