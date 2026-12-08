<script lang="ts">
    import { BaseEdge, EdgeLabel, getBezierPath, type EdgeProps } from '@xyflow/svelte';
    import { cutReasons, sim } from './sim.svelte';

    let {
        id,
        source,
        target,
        sourceHandleId,
        targetHandleId,
        sourceX,
        sourceY,
        targetX,
        targetY,
        sourcePosition,
        targetPosition,
        selected,
    }: EdgeProps = $props();

    let geometry = $derived(
        getBezierPath({ sourceX, sourceY, sourcePosition, targetX, targetY, targetPosition }),
    );
    let value = $derived(sim.snapshot.parts[source]?.outputs[sourceHandleId ?? ''] ?? 0);
    let cut = $derived(sim.snapshot.parts[target]?.cuts[targetHandleId ?? '']);
    let live = $derived(value > 0 && !cut);
</script>

<BaseEdge {id} path={geometry[0]} class="wire {live ? 'live' : ''} {cut ? 'cut' : ''}" />
{#if live}
    <path class="flow" d={geometry[0]} />
{/if}
<EdgeLabel x={geometry[1]} y={geometry[2]} selectEdgeOnClick>
    <span
        class="pill"
        class:live
        class:cut
        class:selected
        title={cut ? cutReasons[cut] : undefined}
    >
        {cut ? 'cut' : `${value} rW`}
    </span>
</EdgeLabel>

<style>
    :global(.svelte-flow__edge-path.wire) {
        stroke: var(--wire-off);
        stroke-width: 1.6;
        stroke-dasharray: 4 5;
    }
    :global(.svelte-flow__edge-path.wire.live) {
        stroke: var(--power);
        stroke-width: 2.2;
        stroke-dasharray: none;
    }
    :global(.svelte-flow__edge-path.wire.cut) {
        stroke: var(--warn);
    }
    :global(.svelte-flow__edge:hover .svelte-flow__edge-path.wire) {
        stroke-width: 3;
    }
    :global(.svelte-flow__edge.selected .svelte-flow__edge-path.wire) {
        stroke: var(--accent);
    }
    .flow {
        fill: none;
        stroke: #fff;
        stroke-width: 1.4;
        stroke-dasharray: 2 14;
        stroke-linecap: round;
        opacity: 0.55;
        pointer-events: none;
        animation: flow 1s linear infinite;
    }
    @keyframes flow {
        to {
            stroke-dashoffset: -16;
        }
    }
    .pill {
        display: inline-block;
        cursor: pointer;
        padding: 2px 6px;
        border: 1px solid var(--wire-off);
        border-radius: 99px;
        background: var(--app);
        color: var(--faint);
        font: 500 10.5px var(--font-num);
        white-space: nowrap;
    }
    .pill.live {
        border-color: var(--power);
        background: var(--power);
        color: var(--accent-text);
    }
    .pill.cut {
        border-color: var(--warn);
        color: var(--warn);
    }
    .pill.selected {
        border-color: var(--accent);
    }
</style>
