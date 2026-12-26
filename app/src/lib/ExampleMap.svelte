<script lang="ts">
    import { picture } from './catalog';
    import type { Example } from './examples.svelte';
    import { TILE, layoutMap } from './map';
    import { isPowered, powerOrigins } from './power.svelte';

    let { example }: { example: Example } = $props();

    let { tiles, wires, width, height } = $derived(layoutMap(example.steps));
    let states = $derived(example.snapshot.parts);
    let origins = $derived(powerOrigins(example.circuit, states));
    let kinds = $derived(new Map(example.circuit.parts.map((part) => [part.id, part.kind])));

    /** The colour of the power in a part, if it's running. */
    function colour(part: string): string | undefined {
        const origin = origins.get(part);
        return origin && `var(--${origin})`;
    }
</script>

<svg viewBox="0 0 {width} {height}" role="img" aria-label="Map of the circuit">
    {#each wires as { from, d } (d)}
        <path {d} style:stroke={states[from.part].outputs[from.port] ? colour(from.part) : null} />
    {/each}
    {#each tiles as { part, x, y } (part)}
        {@const powered = isPowered(states[part])}
        <g class={{ off: !powered }}>
            <rect
                {x}
                {y}
                width={TILE}
                height={TILE}
                rx="8"
                style:stroke={powered ? colour(part) : null}
            />
            <image href={picture(kinds.get(part)!)} x={x + 6} y={y + 6} width="32" height="32" />
        </g>
    {/each}
</svg>

<style>
    svg {
        display: block;
        width: 100%;
        height: 100%;
    }
    path {
        fill: none;
        stroke: var(--wire-off);
        stroke-width: 2.5;
    }
    rect {
        fill: var(--node);
        stroke: var(--wire-off);
        stroke-width: 2;
    }
    .off image {
        opacity: 0.6;
    }
</style>
