<script lang="ts">
    import { picture } from './catalog';
    import { TILE, guide, type GuideWire } from './guide.svelte';

    const COLUMN = 76;
    const PADDING = 24;

    /** Share of the window's height the map may take. */
    const MAX_HEIGHT = 0.4;

    let map: HTMLDivElement;
    let windowHeight = $state(0);
    let mapWidth = $state(0);

    let tiles = $derived(
        guide.steps.map((step, i) => ({
            part: step.part,
            number: i + 1,
            kind: guide.kind(step.part),
            x: PADDING + step.column * COLUMN,
            y: PADDING + step.y,
        })),
    );
    let width = $derived(Math.max(...tiles.map((t) => t.x)) + TILE + PADDING);
    let height = $derived(Math.max(...tiles.map((t) => t.y)) + TILE + PADDING + 12);

    // Shrinks to fit, but not so far that the numbers get hard to read.
    let scale = $derived(
        Math.max(0.7, Math.min(1, mapWidth / width, (windowHeight * MAX_HEIGHT) / height)),
    );

    /** Wires with the step they're run in. */
    let wires = $derived.by(() => {
        const at = new Map(tiles.map((t) => [t.part, t]));
        const all = guide.steps.flatMap((step, i) => step.wires.map((wire) => ({ wire, step: i })));
        // Wires meeting at a part are spread out in the order of where they lead.
        function level(wire: GuideWire, end: 'from' | 'to'): number {
            const other = end === 'from' ? 'to' : 'from';
            const part = wire[end].part;
            const ends = all
                .map((w) => w.wire)
                .filter((w) => w[end].part === part)
                .sort((a, b) => at.get(a[other].part)!.y - at.get(b[other].part)!.y);
            return at.get(part)!.y + (TILE * (ends.indexOf(wire) + 1)) / (ends.length + 1);
        }
        return all.map(({ wire, step }) => {
            const [x1, y1] = [at.get(wire.from.part)!.x + TILE, level(wire, 'from')];
            const [x2, y2] = [at.get(wire.to.part)!.x, level(wire, 'to')];
            if (x2 < x1) {
                // Under the numbers of the parts it leads back past.
                const low =
                    Math.max(at.get(wire.from.part)!.y, at.get(wire.to.part)!.y) + TILE + 24;
                const right = `C${x1 + 24} ${y1} ${x1 + 24} ${low} ${x1} ${low}`;
                const left = `C${x2 - 24} ${low} ${x2 - 24} ${y2} ${x2} ${y2}`;
                return { step, d: `M${x1} ${y1}${right}H${x2}${left}` };
            }
            return { step, d: `M${x1} ${y1}C${x1 + 18} ${y1} ${x2 - 18} ${y2} ${x2} ${y2}` };
        });
    });

    // Keeps the current part in the middle of a circuit too big to show whole.
    $effect(() => {
        const tile = tiles[guide.done];
        if (!tile) return;
        map.scrollTo({
            left: (tile.x + TILE / 2) * scale - map.clientWidth / 2,
            top: (tile.y + TILE / 2) * scale - map.clientHeight / 2,
            behavior: 'smooth',
        });
    });
</script>

<svelte:window bind:innerHeight={windowHeight} />

<div class="map" bind:this={map} bind:clientWidth={mapWidth}>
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
        {#each tiles as { part, number, kind, x, y } (part)}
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
                <image href={picture(kind)} x={x + 6} y={y + 6} width="32" height="32" />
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
