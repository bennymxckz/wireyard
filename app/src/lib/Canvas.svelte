<script lang="ts">
    import {
        Background,
        BackgroundVariant,
        Controls,
        SvelteFlow,
        type NodeTypes,
        type EdgeTypes,
    } from '@xyflow/svelte';
    import PartNode from './PartNode.svelte';
    import PowerEdge from './PowerEdge.svelte';
    import { editor } from './editor.svelte';

    const nodeTypes: NodeTypes = { part: PartNode };
    const edgeTypes: EdgeTypes = { power: PowerEdge };
</script>

<main>
    <SvelteFlow
        bind:nodes={editor.nodes}
        bind:edges={editor.edges}
        {nodeTypes}
        {edgeTypes}
        defaultEdgeOptions={{ type: 'power' }}
        isValidConnection={(c) => editor.canConnect(c)}
        deleteKey={['Backspace', 'Delete']}
        snapGrid={[11, 11]}
        forceColorMode="dark"
    >
        <Background variant={BackgroundVariant.Dots} gap={22} size={2} />
        <Controls showLock={false} />
    </SvelteFlow>
    {#if !editor.nodes.length}
        <p class="hint">Drag a part from the left, or click one, to start a circuit</p>
    {/if}
</main>

<style>
    main {
        grid-area: canvas;
        position: relative;
        min-width: 0;
    }
    .hint {
        position: absolute;
        top: 50%;
        left: 50%;
        transform: translate(-50%, -50%);
        color: var(--faint);
        pointer-events: none;
    }
    main :global(.svelte-flow) {
        --xy-background-color: var(--app);
        --xy-background-pattern-color: var(--grid);
        --xy-connectionline-stroke-default: var(--dim);
        --xy-connectionline-stroke-width-default: 1.6;
        --xy-edge-label-background-color-default: transparent;
        --xy-controls-button-background-color: var(--panel);
        --xy-controls-button-background-color-hover: var(--panel-2);
        --xy-controls-button-color: var(--dim);
        --xy-controls-button-color-hover: var(--text);
        --xy-controls-button-border-color: var(--line);
        --xy-controls-box-shadow: none;
        --xy-selection-background-color: #ffffff0d;
        --xy-selection-border-default: 1px dashed var(--faint);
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
        border-radius: var(--radius-sm);
        overflow: hidden;
    }
</style>
