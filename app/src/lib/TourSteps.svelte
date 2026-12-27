<script lang="ts">
    import { useSvelteFlow } from '@xyflow/svelte';
    import { tick } from 'svelte';
    import Icon from './Icon.svelte';
    import { editor } from './editor.svelte';
    import { placeInView } from './place';
    import { tour, type Step } from './tour.svelte';

    let { step }: { step: Step } = $props();

    interface Box {
        left: number;
        top: number;
        right: number;
        bottom: number;
    }

    /** How long a finished step stays, so its result can be seen. */
    const PAUSE = 700;
    /** Kept free at the edges of the window. */
    const EDGE = 8;
    /** From what's pointed out to the tooltip. */
    const GAP = 20;

    const flow = useSvelteFlow();

    let done = $derived(!!step.done?.());
    let marks = $state.raw<Box[]>([]);
    let lit = $state.raw<Box>();
    let pressed = $state(false);
    /** Whether the whole canvas is in the light. */
    let whole = $derived(pressed ? step.drops : step.lit?.() === 'main');
    let width = $state(0);
    let height = $state(0);
    let last = $derived(tour.index + 1 === tour.steps.length);
    /** The ends of the wire to draw. */
    let wire = $derived(step.joined && !done && marks.length === 2 ? marks : undefined);
    let arrow = $derived.by(() => {
        if (!wire) return;
        const [from, to] = wire.map((b) => [(b.left + b.right) / 2, (b.top + b.bottom) / 2]);
        const [dx, dy] = [to[0] - from[0], to[1] - from[1]];
        // Ends just short of the port.
        const part = 1 - 10 / Math.max(10, Math.hypot(dx, dy));
        return { x1: from[0], y1: from[1], x2: from[0] + dx * part, y2: from[1] + dy * part };
    });

    $effect(() => {
        if (tour.left) tour.stop();
    });

    $effect(() => {
        if (!done) return;
        const timer = setTimeout(() => tour.next(), PAUSE);
        return () => clearTimeout(timer);
    });

    // The part to add may be further down the list.
    $effect(() => {
        const [first] = step.marks?.() ?? [];
        if (first?.startsWith('[data-tour')) {
            tick().then(() => document.querySelector(first)?.scrollIntoView({ block: 'nearest' }));
        }
    });

    // What's pointed out moves with the canvas and the lists, so follow it.
    $effect(() => {
        const marked = step.marks?.() ?? [];
        const shown = whole ? 'main' : step.lit?.();
        let frame = 0;
        const follow = () => {
            const boxes = marked.flatMap((selector) => around(selector) ?? []);
            if (JSON.stringify(boxes) !== JSON.stringify(marks)) marks = boxes;
            const box = shown && around(shown);
            if (JSON.stringify(box) !== JSON.stringify(lit)) lit = box || undefined;
            frame = requestAnimationFrame(follow);
        };
        follow();
        return () => cancelAnimationFrame(frame);
    });

    /** The box around everything that matches and is in view. */
    function around(selector: string): Box | undefined {
        const boxes = [...document.querySelectorAll(selector)].flatMap((element) => {
            const box = element.getBoundingClientRect();
            const view = element.closest('main, aside, header, footer, .side');
            const bounds = view?.getBoundingClientRect();
            const [x, y] = [(box.left + box.right) / 2, (box.top + box.bottom) / 2];
            const inView =
                bounds &&
                x > bounds.left &&
                x < bounds.right &&
                y > bounds.top &&
                y < bounds.bottom;
            return inView ? [box] : [];
        });
        if (!boxes.length) return;
        return {
            left: Math.max(EDGE, Math.min(...boxes.map((b) => b.left))),
            top: Math.max(EDGE, Math.min(...boxes.map((b) => b.top))),
            right: Math.min(innerWidth - EDGE, Math.max(...boxes.map((b) => b.right))),
            bottom: Math.min(innerHeight - EDGE, Math.max(...boxes.map((b) => b.bottom))),
        };
    }

    function clamp(value: number, size: number, limit: number) {
        return Math.max(EDGE, Math.min(value, limit - size - EDGE));
    }

    /** Where the tooltip goes, and where its arrow points from. */
    let place = $derived.by(() => {
        const canvas = document.querySelector('main')!.getBoundingClientRect();
        const [from, to] = marks;
        if (!from) {
            const top = clamp((lit?.bottom ?? canvas.top) + GAP, height, canvas.bottom);
            // A phone on its side keeps room for it next to the canvas.
            if (canvas.left > width) return { left: EDGE, top: canvas.top + EDGE };
            return { left: (innerWidth - width) / 2, top };
        }
        const x = wire ? (from.left + to.right) / 2 : (from.left + from.right) / 2;
        const y = (from.top + from.bottom) / 2;
        // Beside things in the panels, so the rest of the panel stays in view.
        if (y > canvas.top && y < canvas.bottom && (x < canvas.left || x > canvas.right)) {
            const top = clamp(y - height / 2, height, innerHeight);
            return x < canvas.left
                ? { side: 'right', left: from.right + GAP, top, arrow: y - top }
                : { side: 'left', left: from.left - width - GAP, top, arrow: y - top };
        }
        const left = clamp(x - width / 2, width, innerWidth);
        // Clear of everything in the light around it.
        const within = lit && from.top >= lit.top && from.bottom <= lit.bottom;
        const bottom = within ? lit!.bottom + GAP / 2 : from.bottom;
        if (bottom + GAP + height + EDGE < innerHeight) {
            return { side: 'below', left, top: bottom + GAP, arrow: x - left };
        }
        return { side: 'above', left, top: from.top - height - GAP, arrow: x - left };
    });

    function help() {
        step.help?.((kind) => {
            placeInView(flow, kind);
            return editor.selected!.id;
        });
    }
</script>

<svelte:window
    onpointerdowncapture={() => (pressed = true)}
    onpointerupcapture={() => (pressed = false)}
    onpointercancelcapture={() => (pressed = false)}
/>

{#snippet hole({ left, top, right, bottom }: Box, room: number)}
    <rect
        x={left - room}
        y={top - room}
        width={right - left + room * 2}
        height={bottom - top + room * 2}
        rx="10"
    />
{/snippet}

<svg aria-hidden="true">
    <mask id="tour-light">
        <rect width="100%" height="100%" fill="#fff" />
        <g opacity={step.faint ? 0.3 : 1}>
            {#if lit}{@render hole(lit, whole ? 0 : 12)}{/if}
        </g>
        {#each marks as mark, i (i)}{@render hole(mark, 6)}{/each}
    </mask>
    <marker
        id="tour-arrow"
        viewBox="-8 -6 9 12"
        markerWidth="9"
        markerHeight="12"
        markerUnits="userSpaceOnUse"
        orient="auto"
    >
        <path d="M-6 -5 0 0-6 5" />
    </marker>
    <rect class="dim" width="100%" height="100%" mask="url(#tour-light)" />
    <g class="light">
        {#if lit && !whole && !step.faint}{@render hole(lit, 12)}{/if}
        {#each marks as mark, i (i)}{@render hole(mark, 6)}{/each}
    </g>
    {#if arrow}
        <circle cx={arrow.x1} cy={arrow.y1} r="8" />
        <line {...arrow} marker-end="url(#tour-arrow)" />
    {/if}
</svg>

{#key step}
    <section
        aria-label="Walkthrough"
        class={place.side}
        style:left="{place.left}px"
        style:top="{place.top}px"
        style:--arrow="{place.arrow}px"
        bind:offsetWidth={width}
        bind:offsetHeight={height}
    >
        <div aria-live="polite">
            <h2>{step.title}</h2>
            <p>{step.text()}</p>
        </div>
        <footer>
            <span>{tour.index + 1}/{tour.steps.length}</span>
            {#if done}
                <span class="done"><Icon name="check" size={20} /></span>
            {:else}
                {#if !last}
                    <button onclick={() => tour.stop()}>Skip all</button>
                {/if}
                {#if step.done}
                    <button onclick={help}>Do it for me</button>
                {:else}
                    <button class="next" onclick={() => tour.next()}>
                        {last ? 'Finish' : 'Next'}
                    </button>
                {/if}
            {/if}
        </footer>
    </section>
{/key}

<style>
    svg {
        position: fixed;
        z-index: 5;
        inset: 0;
        width: 100%;
        height: 100%;
        pointer-events: none;
    }
    .dim {
        fill: #000;
        opacity: 0.65;
    }
    /* Dimming hardly shows on a dark background, so what's lit gets brighter too. */
    .light {
        fill: #fff;
        opacity: 0.07;
    }
    circle,
    line,
    path {
        fill: none;
        stroke: var(--text);
        stroke-width: 2;
        stroke-linecap: round;
        stroke-linejoin: round;
    }
    line {
        stroke-dasharray: 4 6;
    }
    /* Parts can be dropped and wires dragged through it. */
    section {
        position: fixed;
        z-index: 6;
        width: min(320px, 100vw - 12px);
        padding: 16px 16px 12px;
        border-radius: 12px;
        background: color-mix(in srgb, var(--generated) 16%, var(--panel));
        box-shadow: 0 16px 48px #0009;
        color: color-mix(in srgb, var(--text) 82%, var(--generated));
        pointer-events: none;
        animation: open 200ms var(--ease);
    }
    @keyframes open {
        from {
            opacity: 0;
            scale: 0.97;
        }
    }
    @media (prefers-reduced-motion: reduce) {
        section {
            animation: none;
        }
    }
    :is(.right, .left, .below, .above)::before {
        content: '';
        position: absolute;
        width: 14px;
        height: 14px;
        border-radius: 2px;
        background: inherit;
        rotate: 45deg;
    }
    .right::before,
    .left::before {
        top: clamp(12px, var(--arrow) - 7px, 100% - 26px);
    }
    .right::before {
        left: -6px;
    }
    .left::before {
        right: -6px;
    }
    .below::before,
    .above::before {
        left: clamp(12px, var(--arrow) - 7px, 100% - 26px);
    }
    .below::before {
        top: -6px;
    }
    .above::before {
        bottom: -6px;
    }
    h2 {
        font-size: 16px;
        font-weight: 500;
        line-height: 24px;
        color: var(--generated);
    }
    p {
        margin-top: 4px;
        font-size: 14px;
        line-height: 20px;
        text-wrap: pretty;
    }
    footer {
        display: flex;
        align-items: center;
        gap: 4px;
        height: 32px;
        margin-top: 12px;
    }
    span {
        margin-right: auto;
        font: 12px var(--font-num);
        opacity: 0.7;
    }
    .done {
        margin: 0;
        opacity: 1;
    }
    button {
        height: 32px;
        padding: 0 12px;
        border: 0;
        border-radius: var(--radius);
        background: none;
        font-weight: 500;
        cursor: pointer;
        pointer-events: auto;
        transition: background-color 120ms var(--ease);
    }
    button:hover {
        background: color-mix(in srgb, var(--generated) 16%, transparent);
    }
    button:focus-visible {
        outline-color: var(--generated);
    }
    .next {
        padding: 0 20px;
        background: var(--generated);
        color: var(--app);
    }
    .next:hover {
        background: color-mix(in srgb, var(--generated) 88%, var(--text));
    }
    @media (max-width: 720px), (max-height: 480px) {
        footer,
        button {
            height: 44px;
        }
    }
</style>
