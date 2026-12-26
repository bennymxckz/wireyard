<script lang="ts">
    import { picture } from './catalog';
    import { guide } from './guide.svelte';
    import { TILE, layoutMap } from './map';

    /** Share of the window's height the map may take. */
    const MAX_HEIGHT = 0.4;

    let box: HTMLDivElement;
    let windowHeight = $state(0);
    let mapWidth = $state(0);

    /** Room for the numbers under the bottom row. */
    const NUMBERS = 12;

    let { tiles, wires, width, ...map } = $derived(layoutMap(guide.steps));
    let height = $derived(map.height + NUMBERS);

    // Shrinks to fit, but not so far that the numbers get hard to read.
    let scale = $derived(
        Math.max(0.7, Math.min(1, mapWidth / width, (windowHeight * MAX_HEIGHT) / height)),
    );

    // Keeps the current part in the middle of a circuit too big to show whole.
    $effect(() => {
        const tile = tiles[guide.done];
        if (!tile) return;
        box.scrollTo({
            left: (tile.x + TILE / 2) * scale - box.clientWidth / 2,
            top: (tile.y + TILE / 2) * scale - box.clientHeight / 2,
            behavior: 'smooth',
        });
    });
</script>

<svelte:window bind:innerHeight={windowHeight} />

<div class="map" bind:this={box} bind:clientWidth={mapWidth}>
    <svg
        width={width * scale}
        height={height * scale}
        viewBox="0 0 {width} {height}"
        role="img"
        aria-label="The circuit, with its parts numbered"
    >
        {#each wires as { step, d } (d)}
            <path {d} class:done={step < guide.done} />
        {/each}
        {#each wires.filter((w) => w.step === guide.done) as { d } (d)}
            <path {d} class="current" />
        {/each}
        {#each tiles as { part, x, y }, i (part)}
            {@const number = i + 1}
            <g
                class:done={number <= guide.done}
                class:current={number === guide.done + 1}
                role="button"
                tabindex="-1"
                aria-label="Go to part {number}"
                onclick={() => (guide.done = number - 1)}
                onkeydown={null}
            >
                <rect {x} {y} width={TILE} height={TILE} rx="8" />
                <image
                    href={picture(guide.kind(part))}
                    x={x + 6}
                    y={y + 6}
                    width="32"
                    height="32"
                />
                <text x={x + TILE / 2} y={y + TILE + 14}>{number}</text>
            </g>
        {/each}
    </svg>
</div>

<style>
    .map {
        overflow: auto;
        max-height: calc(40vh + 2px);
        background: var(--panel);
        border: 1px solid var(--line);
        border-radius: 12px;
    }
    svg {
        display: block;
        margin: 0 auto;
    }
    path {
        fill: none;
        stroke: var(--wire-off);
        stroke-width: 1.5;
        stroke-dasharray: 4 4;
    }
    path.done {
        stroke: var(--generated);
        stroke-width: 2;
        stroke-dasharray: none;
    }
    path.current {
        stroke: var(--text);
        stroke-width: 3;
        stroke-dasharray: none;
    }
    g {
        opacity: 0.45;
        outline: none;
        cursor: pointer;
    }
    g:hover {
        opacity: 0.8;
    }
    g.done,
    g.current {
        opacity: 1;
    }
    rect {
        fill: var(--panel-2);
        stroke: var(--line-2);
    }
    .done rect {
        stroke: color-mix(in srgb, var(--generated) 55%, transparent);
    }
    .current rect {
        stroke: var(--text);
        stroke-width: 2;
    }
    text {
        font: 500 11px var(--font-num);
        fill: var(--dim);
        text-anchor: middle;
    }
    .current text {
        fill: var(--text);
    }
</style>
