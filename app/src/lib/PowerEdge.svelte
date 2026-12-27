<script lang="ts">
    import { onDestroy, untrack } from 'svelte';
    import { BaseEdge, EdgeLabel, getBezierPath, type EdgeProps } from '@xyflow/svelte';
    import { live as ai } from './live.svelte';
    import { getRunning } from './running';
    import { cutReasons } from './sim.svelte';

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

    const { sim, power, traces, labels } = getRunning();

    let geometry = $derived(
        getBezierPath({ sourceX, sourceY, sourcePosition, targetX, targetY, targetPosition }),
    );
    let value = $derived(sim.snapshot.parts[source]?.outputs[sourceHandleId ?? ''] ?? 0);
    let cut = $derived(sim.snapshot.parts[target]?.cuts[targetHandleId ?? '']);
    let live = $derived(value > 0 && !cut);
    let origin = $derived(power.origins.get(source));
    let flow = $derived(origin ? `var(--${origin})` : undefined);
    let trace = $derived(traces.colours.get(id));
    let change = $derived(ai.changes.get(id));
    let delay = $derived(change && `${change.delay}ms`);

    // Only ever grows, so the reading stays put while the power goes up and down.
    let digits = $state(1);
    $effect(() => {
        const { length } = String(value);
        digits = Math.max(
            untrack(() => digits),
            length,
        );
    });
    $effect(() => {
        const [path] = geometry;
        const room = cut ? Math.max(digits, 'cut'.length) : digits;
        untrack(() => labels.draw(id, path, room));
    });
    onDestroy(() => labels.remove(id));

    let place = $derived(labels.places.get(id));
    // The ports show the power too, so a wire with no room for it can go without.
    let shown = $derived(place || cut || selected || labels.hovered === id);
</script>

<BaseEdge
    {id}
    path={geometry[0]}
    class="wire {live ? 'live' : ''} {cut ? 'cut' : ''} {trace ? 'traced' : ''} {change
        ? 'added'
        : ''}"
    style="{flow ? `--flow: ${flow};` : ''}{trace ? `--trace: ${trace};` : ''}{delay
        ? `--delay: ${delay};`
        : ''}"
/>
{#if live}
    <path
        class="flow"
        class:added={change}
        d={geometry[0]}
        style:--flow={flow}
        style:--delay={delay}
    />
{/if}
{#if shown}
    <EdgeLabel
        x={place?.x ?? geometry[1]}
        y={place?.y ?? geometry[2]}
        selectEdgeOnClick
        class={place ? '' : 'unplaced'}
    >
        <span
            class="reading"
            class:live
            class:cut
            class:selected
            class:added={change}
            style:--flow={flow}
            style:--delay={delay}
            title={cut ? cutReasons[cut] : undefined}
        >
            {#if cut}cut{:else if place?.short}{value}{:else}{value} rW{/if}
        </span>
    </EdgeLabel>
{/if}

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
    /* Shown over its wire, where it mustn't take the pointer from it. */
    :global(.svelte-flow__edge-label.unplaced) {
        pointer-events: none !important;
    }
    /* An AI tool just added the wire. */
    :global(.svelte-flow__edge-path.wire.added),
    .reading.added {
        animation: appear 240ms var(--ease) var(--delay) backwards;
    }
    .flow.added {
        animation:
            flow 1s linear infinite,
            appear 240ms var(--ease) var(--delay) backwards;
    }
    @media (prefers-reduced-motion: reduce) {
        :global(.svelte-flow__edge-path.wire.added),
        .reading.added,
        .flow,
        .flow.added {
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
