<script lang="ts">
    import {
        Background,
        BackgroundVariant,
        Controls,
        SvelteFlow,
        type Edge,
        type Node,
    } from '@xyflow/svelte';

    let nodes = $state.raw<Node[]>([]);
    let edges = $state.raw<Edge[]>([]);
</script>

<main>
    <SvelteFlow bind:nodes bind:edges forceColorMode="dark">
        <Background variant={BackgroundVariant.Dots} gap={22} size={2} />
        <Controls showLock={false} />
    </SvelteFlow>
</main>

<style>
    main {
        grid-area: canvas;
        position: relative;
        min-width: 0;
    }
    main :global(.svelte-flow) {
        --xy-background-color: var(--app);
        --xy-background-pattern-color: var(--grid);
        --xy-controls-button-background-color: var(--panel);
        --xy-controls-button-background-color-hover: var(--panel-2);
        --xy-controls-button-color: var(--dim);
        --xy-controls-button-color-hover: var(--text);
        --xy-controls-button-border-color: var(--line);
        --xy-controls-box-shadow: none;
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
