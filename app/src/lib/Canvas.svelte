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
    import { editor } from './editor.svelte';
    import { power } from './power.svelte';
    import { setRunning } from './running';
    import { phone } from './screen.svelte';
    import { settings } from './settings.svelte';
    import { sim } from './sim.svelte';
    import { traces } from './traces.svelte';

    setRunning({ editor, sim, power, traces });

    const nodeTypes: NodeTypes = { part: PartNode };
    const edgeTypes: EdgeTypes = { power: PowerEdge };
    const { deleteElements, fitView, getInternalNode } = useSvelteFlow();
    const updateNodeInternals = useUpdateNodeInternals();
    const viewport = useViewport();

    // Each node design puts the ports in a different place.
    $effect(() => {
        void settings.nodeStyle;
        requestAnimationFrame(() => updateNodeInternals(editor.nodes.map((n) => n.id)));
    });

    // Turning a phone would leave the circuit off to one side.
    let width = $state(0);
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

    type Points = Record<string, [number, number]>;

    interface Size {
        width: number;
        height: number;
        /** How far down the first port is. */
        port: number;
    }

    /** The sizes of the parts drawn so far. */
    function partSizes(): Record<string, Size> {
        const sizes: Record<string, Size> = {};
        for (const { id } of editor.nodes) {
            const node = getInternalNode(id);
            const { source, target } = node?.internals.handleBounds ?? {};
            const ports = [...(source ?? []), ...(target ?? [])].map((p) => p.y + p.height / 2);
            if (!node?.measured.width || !node.measured.height || !ports.length) continue;
            sizes[id] = {
                width: Math.round(node.measured.width),
                height: Math.round(node.measured.height),
                port: Math.round(Math.min(...ports)),
            };
        }
        return sizes;
    }

    /**
     * Lays out the circuit, spacing parts by their size in the current node
     * design. With `all` false, only parts opened without a position move.
     */
    async function arrange(all = true, label?: string) {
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
            sizes: partSizes(),
            all,
        });
        // More may have been added in the meantime.
        editor.unplaced = new Set([...editor.unplaced].filter((id) => !(id in arranged)));
        editor.moveParts(arranged, all, label);
        requestAnimationFrame(() => fitView({ duration: 300 }));
    }

    // Parts without positions, from a file or an AI tool, are placed once
    // they're drawn, when their sizes are known.
    $effect(() => {
        if (!editor.nodes.every((n) => n.measured?.width)) return;
        const label = editor.rearrange;
        if (label) {
            editor.rearrange = undefined;
            untrack(() => arrange(true, label));
        } else if (editor.unplaced.size) {
            untrack(() => arrange(false));
        } else if (editor.opened) {
            untrack(() => fitView());
        }
        editor.opened = false;
    });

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

<main bind:clientWidth={width} class={{ far: viewport.current.zoom < 0.2 }}>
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
