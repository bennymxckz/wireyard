<script lang="ts">
    import {
        Background,
        BackgroundVariant,
        ControlButton,
        Controls,
        SvelteFlow,
        useSvelteFlow,
        useUpdateNodeInternals,
        type NodeTypes,
        type EdgeTypes,
    } from '@xyflow/svelte';
    import { invoke } from '@tauri-apps/api/core';
    import { untrack } from 'svelte';
    import ContextMenu, { type MenuItem } from './ContextMenu.svelte';
    import Icon from './Icon.svelte';
    import PartNode from './PartNode.svelte';
    import PowerEdge from './PowerEdge.svelte';
    import { editor } from './editor.svelte';
    import { settings } from './settings.svelte';

    const nodeTypes: NodeTypes = { part: PartNode };
    const edgeTypes: EdgeTypes = { power: PowerEdge };
    const { deleteElements, fitView } = useSvelteFlow();
    const updateNodeInternals = useUpdateNodeInternals();

    // Each node design puts the ports in a different place.
    $effect(() => {
        void settings.nodeStyle;
        requestAnimationFrame(() => updateNodeInternals(editor.nodes.map((n) => n.id)));
    });

    let menu = $state<{ x: number; y: number; items: MenuItem[] }>();

    function open(event: MouseEvent, items: MenuItem[]) {
        event.preventDefault();
        menu = { x: event.clientX, y: event.clientY, items };
    }

    type Points = Record<string, [number, number]>;

    /**
     * Lays out the circuit, spacing parts by their size in the current node
     * design. With `all` false, only parts opened without a position move.
     */
    async function arrange(all = true) {
        if (!editor.nodes.length) return;
        const sizes: Points = {};
        const positions: Points = {};
        for (const n of editor.nodes) {
            if (n.measured?.width && n.measured.height) {
                sizes[n.id] = [Math.round(n.measured.width), Math.round(n.measured.height)];
            }
            if (!all && !editor.unplaced.has(n.id)) {
                positions[n.id] = [Math.round(n.position.x), Math.round(n.position.y)];
            }
        }
        const arranged = await invoke<Points>('arrange', {
            circuit: editor.circuit,
            positions,
            sizes,
            all,
        });
        editor.unplaced = new Set();
        editor.moveParts(arranged, all);
        requestAnimationFrame(() => fitView({ duration: 300 }));
    }

    // Parts from a file without positions are placed once they're drawn, when
    // their sizes are known.
    $effect(() => {
        if (editor.unplaced.size && editor.nodes.every((n) => n.measured?.width)) {
            untrack(() => arrange(false));
        }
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

<main>
    <SvelteFlow
        bind:nodes={editor.nodes}
        bind:edges={editor.edges}
        {nodeTypes}
        {edgeTypes}
        defaultEdgeOptions={{ type: 'power' }}
        isValidConnection={(c) => editor.canConnect(c)}
        deleteKey={['Backspace', 'Delete']}
        snapGrid={[12, 12]}
        forceColorMode="dark"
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
        <Background variant={BackgroundVariant.Lines} gap={24} lineWidth={1} />
        <Background id="major" variant={BackgroundVariant.Lines} gap={120} lineWidth={1} />
        <Controls showLock={false}>
            {#snippet after()}
                <ControlButton title="Arrange circuit (Ctrl+L)" onclick={() => arrange()}>
                    <Icon name="arrange" />
                </ControlButton>
            {/snippet}
        </Controls>
    </SvelteFlow>
    {#if menu}
        <ContextMenu {...menu} onclose={() => (menu = undefined)} />
    {/if}
    {#if !editor.nodes.length}
        <div class="start">
            <p>Drag a part from the left, or click one, to start a circuit</p>
            <dl>
                <dt><kbd>/</kbd></dt>
                <dd>Search parts</dd>
                <dt><kbd>Space</kbd></dt>
                <dd>Play or pause</dd>
                <dt><kbd>.</kbd></dt>
                <dd>Step one tick</dd>
                <dt><kbd>Ctrl</kbd><kbd>L</kbd></dt>
                <dd>Arrange the circuit</dd>
                <dt><kbd>Ctrl</kbd><kbd>O</kbd></dt>
                <dd>Open a circuit</dd>
            </dl>
        </div>
    {/if}
</main>

<style>
    main {
        grid-area: canvas;
        position: relative;
        min-width: 0;
    }
    .start {
        position: absolute;
        top: 50%;
        left: 50%;
        width: 320px;
        padding: 24px;
        transform: translate(-50%, -50%);
        border: 1px solid var(--line);
        border-radius: 16px;
        background: var(--panel);
        pointer-events: none;
    }
    .start p {
        margin-bottom: 20px;
        color: var(--dim);
        line-height: 20px;
    }
    .start dl {
        display: grid;
        grid-template-columns: 96px 1fr;
        align-items: center;
        row-gap: 12px;
    }
    .start dt {
        display: flex;
        gap: 4px;
    }
    .start dd {
        color: var(--faint);
    }
    kbd {
        display: grid;
        place-items: center;
        min-width: 24px;
        height: 24px;
        padding: 0 8px;
        border: 1px solid var(--line-2);
        border-bottom-width: 2px;
        border-radius: 6px;
        background: var(--panel-2);
        font: 12px var(--font-num);
        color: var(--dim);
    }
    main :global(.svelte-flow) {
        --xy-background-color: var(--app);
        --xy-background-pattern-color: #ededed0a;
        --xy-connectionline-stroke-default: var(--dim);
        --xy-connectionline-stroke-width-default: 1.5;
        --xy-edge-label-background-color-default: transparent;
        --xy-controls-button-background-color: var(--panel);
        --xy-controls-button-background-color-hover: var(--panel-2);
        --xy-controls-button-color: var(--dim);
        --xy-controls-button-color-hover: var(--text);
        --xy-controls-button-border-color: var(--line);
        --xy-controls-box-shadow: none;
        --xy-selection-background-color: #ededed0a;
        --xy-selection-border-default: 1px dashed var(--faint);
    }
    main :global(#major .svelte-flow__background-pattern) {
        stroke: #ededed14;
    }
    main :global(.svelte-flow__background#major) {
        background: none;
    }
    main :global(.svelte-flow__attribution) {
        background: none;
        opacity: 0.4;
    }
    main :global(.svelte-flow__attribution a) {
        color: var(--faint);
    }
    main :global(.svelte-flow__controls) {
        border: 1px solid var(--line);
        border-radius: var(--radius);
        overflow: hidden;
    }
    main :global(.svelte-flow__controls-button) {
        width: 32px;
        height: 32px;
        padding: 8px;
    }
</style>
