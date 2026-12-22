<script lang="ts">
    import { BaseEdge, EdgeLabel, getBezierPath, type EdgeProps } from '@xyflow/svelte';
    import { power } from './power.svelte';
    import { cutReasons, sim } from './sim.svelte';
    import { traces } from './traces.svelte';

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
    let origin = $derived(power.origins.get(source));
    let flow = $derived(origin ? `var(--${origin})` : undefined);
    let trace = $derived(traces.colours.get(id));
</script>

<BaseEdge
    {id}
    path={geometry[0]}
    class="wire {live ? 'live' : ''} {cut ? 'cut' : ''} {trace ? 'traced' : ''}"
    style="{flow ? `--flow: ${flow};` : ''}{trace ? `--trace: ${trace};` : ''}"
/>
{#if live}
    <path class="flow" d={geometry[0]} style:--flow={flow} />
{/if}
<EdgeLabel x={geometry[1]} y={geometry[2]} selectEdgeOnClick>
    <span
        class="reading"
        class:live
        class:cut
        class:selected
        style:--flow={flow}
        title={cut ? cutReasons[cut] : undefined}
    >
        {cut ? 'cut' : `${value} rW`}
    </span>
</EdgeLabel>

<style>
    :global(.svelte-flow__edge-path.wire) {
        stroke: var(--wire-off);
        stroke-width: 1.5;
        stroke-dasharray: 4 4;
        transition: stroke 180ms var(--ease);
    }
    :global(.svelte-flow__edge-path.wire.live) {
        stroke: var(--flow, var(--power));
        stroke-width: 2;
        stroke-dasharray: none;
    }
    :global(.svelte-flow__edge-path.wire.traced) {
        stroke: color-mix(in srgb, var(--trace) 45%, var(--wire-off));
    }
    :global(.svelte-flow__edge-path.wire.traced.live) {
        stroke: var(--trace);
    }
    :global(.svelte-flow__edge-path.wire.cut) {
        stroke: var(--bad);
    }
    :global(.svelte-flow__edge:hover .svelte-flow__edge-path.wire) {
        stroke-width: 3;
    }
    :global(.svelte-flow__edge.selected .svelte-flow__edge-path.wire) {
        stroke: var(--accent);
    }
    /* Current moving along a live wire. */
    .flow {
        fill: none;
        stroke: color-mix(in srgb, var(--flow, var(--power)) 25%, var(--glow));
        stroke-width: 1.5;
        stroke-dasharray: 2 14;
        stroke-linecap: round;
        opacity: 0.6;
        pointer-events: none;
        animation: flow 1s linear infinite;
    }
    @keyframes flow {
        to {
            stroke-dashoffset: -16;
        }
    }
    @media (prefers-reduced-motion: reduce) {
        .flow {
            animation: none;
        }
    }
    .reading {
        display: inline-block;
        height: 20px;
        padding: 0 4px;
        border: 1px solid var(--line-2);
        border-radius: var(--radius-sm);
        background: var(--app);
        color: var(--faint);
        font: 12px/18px var(--font-num);
        font-variant-numeric: tabular-nums;
        white-space: nowrap;
        cursor: pointer;
    }
    .reading.live {
        border-color: color-mix(in srgb, var(--flow, var(--power)) 30%, transparent);
        color: var(--flow, var(--power));
    }
    .reading.cut {
        border-color: color-mix(in srgb, var(--bad) 40%, transparent);
        color: var(--bad);
    }
    .reading.selected {
        border-color: var(--accent);
    }
</style>
