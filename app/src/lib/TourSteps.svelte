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
        width: number;
        height: number;
    }

    /** Keeps the outline of something at the edge of the screen in view. */
    const EDGE = 6;

    const flow = useSvelteFlow();

    let done = $derived(!step.task || step.task.done());
    let marks = $derived(done && step.task ? step.task.marks : step.marks);
    let boxes = $state.raw<Box[]>([]);
    /** The ends of the wire to draw. */
    let wire = $derived(step.joined && !done && boxes.length === 2 ? boxes : undefined);

    $effect(() => {
        if (tour.left) tour.stop();
    });

    // The part to add may be further down the list.
    $effect(() => {
        const [first] = step.marks?.() ?? [];
        if (first?.startsWith('[data-tour')) {
            tick().then(() => document.querySelector(first)?.scrollIntoView({ block: 'nearest' }));
        }
    });

    // What's marked moves with the canvas and the lists, so follow it.
    $effect(() => {
        const selectors = marks?.() ?? [];
        let frame = 0;
        const follow = () => {
            const next = selectors.flatMap(locate);
            if (JSON.stringify(next) !== JSON.stringify(boxes)) boxes = next;
            frame = requestAnimationFrame(follow);
        };
        follow();
        return () => cancelAnimationFrame(frame);
    });

    /** Where an element is on the screen, if it's in view. */
    function locate(selector: string): Box[] {
        const element = document.querySelector(selector);
        const view = element?.closest('main, aside, header, footer, .side');
        if (!element || !view) return [];
        const box = element.getBoundingClientRect();
        const bounds = view.getBoundingClientRect();
        const [x, y] = [box.left + box.width / 2, box.top + box.height / 2];
        if (x < bounds.left || x > bounds.right || y < bounds.top || y > bounds.bottom) return [];
        const left = Math.max(box.left, EDGE);
        const top = Math.max(box.top, EDGE);
        const width = Math.min(box.right, innerWidth - EDGE) - left;
        const height = Math.min(box.bottom, innerHeight - EDGE) - top;
        return [{ left, top, width, height }];
    }

    function help() {
        step.task?.help((kind) => {
            placeInView(flow, kind);
            return editor.selected!.id;
        });
    }
</script>

<section aria-label="Walkthrough">
    <div class="text" aria-live="polite">
        <h2>
            {step.title}
            <span class="count"><b>{tour.index + 1}</b>/{tour.steps.length}</span>
        </h2>
        {#if done && step.task}
            <p class="result"><Icon name="check" /> {step.task.result}</p>
        {:else}
            <p>{step.text}</p>
        {/if}
    </div>
    <div class="actions">
        {#if tour.index + 1 < tour.steps.length}
            <button class="quiet" onclick={() => tour.stop()}>Skip the rest</button>
        {/if}
        {#if tour.index > 0 && !step.opens}
            <button onclick={() => tour.back()}>Back</button>
        {/if}
        {#if done}
            <button class="next" onclick={() => tour.next()}>
                {tour.index + 1 < tour.steps.length ? 'Next' : 'Finish'}
            </button>
        {:else}
            <button onclick={help}>Do it for me</button>
        {/if}
    </div>
</section>

<div class="marks" aria-hidden="true">
    {#if wire}
        <svg>
            <line
                x1={wire[0].left + wire[0].width / 2}
                y1={wire[0].top + wire[0].height / 2}
                x2={wire[1].left + wire[1].width / 2}
                y2={wire[1].top + wire[1].height / 2}
            />
        </svg>
    {/if}
    {#each boxes as { left, top, width, height }, i (i)}
        <div
            class="mark"
            style:left="{left}px"
            style:top="{top}px"
            style:width="{width}px"
            style:height="{height}px"
        ></div>
    {/each}
</div>

<style>
    section {
        grid-area: tour;
        display: flex;
        align-items: center;
        gap: 24px;
        min-height: 104px;
        padding: 16px 20px;
        background: var(--panel);
        border-top: 1px solid var(--line);
    }
    .text {
        flex: 1;
        min-width: 0;
        max-width: 640px;
    }
    h2 {
        display: flex;
        align-items: baseline;
        gap: 12px;
        font-size: 16px;
        font-weight: 500;
        line-height: 24px;
    }
    .count {
        font: 12px var(--font-num);
        color: var(--faint);
    }
    .count b {
        font-weight: 500;
        color: var(--generated);
    }
    p {
        margin-top: 4px;
        font-size: 14px;
        line-height: 20px;
        color: var(--dim);
        text-wrap: pretty;
    }
    .result {
        display: flex;
        gap: 8px;
        color: var(--text);
    }
    .result :global(svg) {
        flex: none;
        margin-top: 2px;
        color: var(--good);
    }
    .actions {
        display: flex;
        flex: none;
        gap: 8px;
        margin-left: auto;
    }
    button {
        height: 36px;
        padding: 0 16px;
        border: 1px solid var(--line-2);
        border-radius: var(--radius);
        background: none;
        font-weight: 500;
        white-space: nowrap;
        cursor: pointer;
        transition: background-color 120ms var(--ease);
    }
    button:hover {
        background: var(--panel-2);
    }
    .quiet {
        border-color: transparent;
        color: var(--dim);
    }
    .next {
        border-color: transparent;
        background: var(--accent);
        color: var(--accent-text);
    }
    .next:hover {
        background: var(--accent-hover);
    }
    .marks {
        position: fixed;
        z-index: 5;
        inset: 0;
        pointer-events: none;
    }
    .mark {
        position: absolute;
        border-radius: var(--radius);
        outline: 2px solid var(--generated);
        outline-offset: 3px;
    }
    svg {
        width: 100%;
        height: 100%;
    }
    line {
        stroke: var(--generated);
        stroke-width: 2;
        stroke-dasharray: 6 6;
    }
    @media (max-width: 720px), (max-height: 480px) {
        section {
            gap: 12px;
            padding: 12px 16px;
        }
        button {
            height: 44px;
        }
    }
    @media (max-width: 720px) {
        section {
            flex-direction: column;
            align-items: stretch;
        }
        .actions {
            justify-content: end;
            margin: 0;
        }
        .quiet {
            margin: 0 auto 0 -16px;
        }
    }
</style>
