<script lang="ts">
    import {
        Background,
        BackgroundVariant,
        ControlButton,
        Controls,
        SvelteFlow,
        useSvelteFlow,
        useUpdateNodeInternals,
        useViewport,
        type NodeTypes,
        type EdgeTypes,
    } from '@xyflow/svelte';
    import { invoke } from '$platform';
    import { untrack } from 'svelte';
    import ContextMenu, { type MenuItem } from './ContextMenu.svelte';
    import Icon from './Icon.svelte';
    import PartNode from './PartNode.svelte';
    import PowerEdge from './PowerEdge.svelte';
    import RoomNotice from './RoomNotice.svelte';
    import { circuitDocument } from './document.svelte';
    import { editor, MADE_ROOM } from './editor.svelte';
    import { Labels } from './labels.svelte';
    import { power } from './power.svelte';
    import { Room, type Points, type Sizes } from './room';
    import { setRunning } from './running';
    import { phone } from './screen.svelte';
    import { settings } from './settings.svelte';
    import { sim } from './sim.svelte';
    import { traces } from './traces.svelte';

    const labels = new Labels(editor);
    setRunning({ editor, sim, power, traces, labels });

    const nodeTypes: NodeTypes = { part: PartNode };
    const edgeTypes: EdgeTypes = { power: PowerEdge };
    const { deleteElements, fitView, getInternalNode, getNodesBounds, setViewport } =
        useSvelteFlow();
    const updateNodeInternals = useUpdateNodeInternals();
    const viewport = useViewport();
    const room = new Room(editor, getInternalNode);

    let width = $state(0);
    let height = $state(0);
    /** Whether to say that parts were moved. */
    let madeRoom = $state(false);

    // Each node design has its own size and puts the ports in a different place.
    let design = settings.nodeStyle;
    let redesigned: Promise<unknown> = Promise.resolve();
    $effect(() => {
        if (settings.nodeStyle === design) return;
        design = settings.nodeStyle;
        const before = untrack(() => room.sizes());
        const whole = untrack(wholeCircuitShown);
        redesigned = nextFrame().then(async () => {
            updateNodeInternals(editor.nodes.map((n) => n.id));
            // That also waits for a frame, so the new sizes are known after it.
            await nextFrame();
            await fitDesign(before, whole);
        });
    });

    function nextFrame() {
        return new Promise(requestAnimationFrame);
    }

    function wholeCircuitShown(): boolean {
        const { x, y, zoom } = viewport.current;
        const bounds = getNodesBounds(editor.nodes);
        const left = bounds.x * zoom + x;
        const top = bounds.y * zoom + y;
        return (
            left >= 0 &&
            top >= 0 &&
            left + bounds.width * zoom <= width &&
            top + bounds.height * zoom <= height
        );
    }

    /** Makes room for the parts in a new design, without losing the user's place. */
    async function fitDesign(before: Sizes, whole: boolean) {
        if (!editor.nodes.length || editor.unplaced.size) return;
        const { x, y, zoom } = viewport.current;
        const fromMiddle = ({ position }: { position: { x: number; y: number } }) =>
            Math.hypot(position.x * zoom + x - width / 2, position.y * zoom + y - height / 2);
        const nearest = editor.nodes.reduce((a, b) => (fromMiddle(b) < fromMiddle(a) ? b : a));
        if (!(await room.make(before))) return;
        madeRoom = true;
        const now = editor.nodes.find((n) => n.id === nearest.id);
        if (whole) {
            requestAnimationFrame(() => fitView({ duration: 300 }));
        } else if (now) {
            setViewport({
                x: x - (now.position.x - nearest.position.x) * zoom,
                y: y - (now.position.y - nearest.position.y) * zoom,
                zoom,
            });
        }
    }

    // Turning a phone would leave the circuit off to one side.
    $effect(() => {
        void width;
        if (phone.current) requestAnimationFrame(() => fitView());
    });

    let menu = $state<{ x: number; y: number; items: MenuItem[] }>();

    function open(event: MouseEvent, items: MenuItem[]) {
        event.preventDefault();
        if (phone.current) return;
        menu = { x: event.clientX, y: event.clientY, items };
    }

    /**
     * Lays out the circuit, spacing parts by their size in the current node
     * design. With `all` false, only parts opened without a position move.
     */
    async function arrange(all = true, label?: string) {
        await redesigned;
        if (!editor.nodes.length) return;
        const positions: Points = {};
        for (const n of editor.nodes) {
            if (!all && !editor.unplaced.has(n.id)) {
                positions[n.id] = [Math.round(n.position.x), Math.round(n.position.y)];
            }
        }
        const arranged = await invoke<Points>('arrange', {
            circuit: editor.circuit,
            positions,
            sizes: room.sizes(),
            all,
        });
        editor.arrange(arranged, all, label);
        requestAnimationFrame(() => fitView({ duration: 300 }));
    }

    // Parts without positions, from a file or an AI tool, are placed once
    // they're drawn, when their sizes are known.
    $effect(() => {
        if (!editor.nodes.every((n) => n.measured?.width)) return;
        const label = editor.rearrange;
        if (label) {
            editor.rearrange = undefined;
            untrack(() => arrangeForUser(label));
        } else if (editor.opened) {
            untrack(showOpened);
        } else if (editor.unplaced.size) {
            untrack(() => arrange(false));
        }
        editor.opened = false;
    });

    /** Arranges the circuit when it wasn't the user who asked, so a layout they made is kept. */
    async function arrangeForUser(label: string) {
        if (!editor.handmade) return arrange(true, label);
        if (editor.unplaced.size) await arrange(false);
        madeRoom = await room.make();
    }

    /** Shows all of a circuit that was just opened, with its parts clear of each other. */
    async function showOpened() {
        const { dirty } = circuitDocument;
        if (editor.unplaced.size) await arrange(false);
        else fitView();
        madeRoom = await room.make();
        if (madeRoom) requestAnimationFrame(() => fitView());
        if (!dirty) circuitDocument.markSaved();
    }

    function onkeydown(event: KeyboardEvent) {
        if (event.target instanceof HTMLInputElement) return;
        if ((event.ctrlKey || event.metaKey) && event.key.toLowerCase() === 'l') {
            event.preventDefault();
            arrange();
        }
    }

    function deletePartsItem(nodes: { id: string }[]): MenuItem {
        const label = nodes.length > 1 ? `Delete ${nodes.length} parts` : 'Delete part';
        return deleteItem(label, { nodes: nodes.map(({ id }) => ({ id })) });
    }

    function deleteItem(label: string, target: Parameters<typeof deleteElements>[0]): MenuItem {
        return { label, shortcut: 'Del', danger: true, action: () => deleteElements(target) };
    }
</script>

<svelte:window {onkeydown} />

<main
    bind:clientWidth={width}
    bind:clientHeight={height}
    class={{ far: viewport.current.zoom < 0.2 }}
>
    <SvelteFlow
        bind:nodes={editor.nodes}
        bind:edges={editor.edges}
        {nodeTypes}
        {edgeTypes}
        defaultEdgeOptions={{ type: 'power' }}
        isValidConnection={(c) => editor.canConnect(c)}
        deleteKey={phone.current ? null : ['Backspace', 'Delete']}
        nodesDraggable={!phone.current}
        nodesConnectable={!phone.current}
        elementsSelectable={!phone.current}
        minZoom={0.05}
        snapGrid={[12, 12]}
        forceColorMode={settings.colours}
        onnodedragstop={() => editor.checkpoint()}
        onedgepointerenter={({ edge }) => (labels.hovered = edge.id)}
        onedgepointerleave={() => (labels.hovered = undefined)}
        onnodecontextmenu={({ event, node }) => {
            const selected = editor.nodes.filter((n) => n.selected);
            open(event, [deletePartsItem(node.selected ? selected : [node])]);
        }}
        onselectioncontextmenu={({ event, nodes }) => open(event, [deletePartsItem(nodes)])}
        onedgecontextmenu={({ event, edge }) =>
            open(event, [deleteItem('Delete wire', { edges: [{ id: edge.id }] })])}
        onpanecontextmenu={({ event }) =>
            open(event, [
                { label: 'Arrange circuit', shortcut: 'Ctrl+L', action: () => arrange() },
            ])}
    >
        <Background variant={BackgroundVariant.Dots} gap={24} size={1.5} />
        <Controls showLock={false} showZoom={!phone.current}>
            {#snippet after()}
                {#if !phone.current}
                    <ControlButton title="Arrange circuit (Ctrl+L)" onclick={() => arrange()}>
                        <Icon name="arrange" />
                    </ControlButton>
                {/if}
            {/snippet}
        </Controls>
    </SvelteFlow>
    {#if menu}
        <ContextMenu {...menu} onclose={() => (menu = undefined)} />
    {/if}
    {#if madeRoom && editor.undoLabel === MADE_ROOM && !phone.current}
        <RoomNotice onclose={() => (madeRoom = false)} />
    {/if}
    {#if !editor.nodes.length}
        <p class="hint">
            {phone.current
                ? 'Open an example or a shared link to see a circuit here. Building one needs a bigger screen.'
                : 'Drag a part from the left, or click one, to start a circuit'}
        </p>
    {/if}
</main>

<style>
    /* Too small to see, and slow with a hundred parts on a phone. */
    .far :global(:is(.node, .svelte-flow__edge) *),
    .far :global(.node::after) {
        animation: none !important;
    }

    main {
        grid-area: canvas;
        position: relative;
        min-width: 0;
    }
    .hint {
        position: absolute;
        top: 50%;
        left: 50%;
        width: max-content;
        max-width: calc(100% - 48px);
        transform: translate(-50%, -50%);
        text-align: center;
        color: var(--faint);
        pointer-events: none;
    }
    :global(body .svelte-flow) {
        --xy-background-color: var(--app);
        --xy-background-pattern-color: var(--grid);
        --xy-connectionline-stroke-default: var(--dim);
        --xy-connectionline-stroke-width-default: 1.5;
        --xy-edge-label-background-color-default: transparent;
        --xy-controls-button-background-color: var(--panel);
        --xy-controls-button-background-color-hover: var(--panel-2);
        --xy-controls-button-color: var(--dim);
        --xy-controls-button-color-hover: var(--text);
        --xy-controls-button-border-color: var(--line);
        --xy-controls-box-shadow: none;
        --xy-selection-background-color: color-mix(in srgb, var(--accent) 4%, transparent);
        --xy-selection-border-default: 1px dashed var(--faint);
    }
    :global(body .svelte-flow__attribution) {
        background: none;
        opacity: 0.4;
    }
    :global(body .svelte-flow__attribution a) {
        color: var(--faint);
    }
    :global(body .svelte-flow__controls) {
        border: 1px solid var(--line);
        border-radius: var(--radius);
        overflow: hidden;
    }
    :global(body .svelte-flow__controls-button) {
        width: 32px;
        height: 32px;
        padding: 8px;
    }
</style>
