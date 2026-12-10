<script lang="ts">
    import Icon from './Icon.svelte';
    import PartIcon from './PartIcon.svelte';
    import { useSvelteFlow } from '@xyflow/svelte';
    import type { Category, PartInfo } from './catalog';
    import { editor } from './editor.svelte';

    let { parts, error }: { parts: PartInfo[]; error?: string } = $props();

    const groups: [Category, string][] = [
        ['source', 'Sources'],
        ['distribution', 'Distribution'],
        ['logic', 'Logic'],
        ['consumer', 'Consumers'],
    ];

    let query = $state('');
    let search: HTMLInputElement;

    let matching = $derived.by(() => {
        const q = query.trim().toLowerCase();
        return q ? parts.filter((p) => p.name.toLowerCase().includes(q)) : parts;
    });

    // Parts are dragged with pointer events rather than HTML drag and drop, which
    // put dropped parts off screen in the Windows webview.
    const { screenToFlowPosition } = useSvelteFlow();
    let drag = $state<{ part: PartInfo; x: number; y: number; moved: boolean }>();
    let start = { x: 0, y: 0 };

    function place(part: PartInfo, x: number, y: number) {
        // Centre the node on the point rather than hanging it off the corner.
        editor.addPart(part.kind, screenToFlowPosition({ x: x - 86, y: y - 50 }));
    }

    function onpointerdown(event: PointerEvent, part: PartInfo) {
        if (event.button !== 0) return;
        event.preventDefault();
        start = { x: event.clientX, y: event.clientY };
        drag = { part, ...start, moved: false };
    }

    function onpointermove(event: PointerEvent) {
        if (!drag) return;
        drag.x = event.clientX;
        drag.y = event.clientY;
        drag.moved ||= Math.hypot(drag.x - start.x, drag.y - start.y) > 4;
    }

    function onpointerup(event: PointerEvent) {
        if (!drag) return;
        const { part, moved } = drag;
        drag = undefined;
        const canvas = document.querySelector('.svelte-flow')?.getBoundingClientRect();
        if (!canvas) return;
        if (!moved) {
            place(part, canvas.left + canvas.width / 2, canvas.top + canvas.height / 2);
        } else if (
            document.elementFromPoint(event.clientX, event.clientY)?.closest('.svelte-flow')
        ) {
            place(part, event.clientX, event.clientY);
        }
    }

    function onkeydown(event: KeyboardEvent) {
        if (event.key === 'Escape') drag = undefined;
        if (event.key === '/' && document.activeElement !== search) {
            event.preventDefault();
            search.focus();
        }
    }
</script>

<svelte:window {onkeydown} {onpointermove} {onpointerup} />

<aside>
    <label class="search">
        <Icon name="search" size={14} />
        <input
            bind:this={search}
            bind:value={query}
            placeholder="Search parts"
            spellcheck="false"
        />
        <kbd>/</kbd>
    </label>
    <div class="list">
        {#if error}
            <p class="empty">Couldn't load parts: {error}</p>
        {/if}
        {#each groups as [category, title] (category)}
            {@const items = matching.filter((p) => p.category === category)}
            {#if items.length}
                <section>
                    <h4>{title}<span>{items.length}</span></h4>
                    <div class="grid">
                        {#each items as part (part.kind)}
                            <div
                                class="item"
                                title="Drag onto the canvas, or click to add"
                                role="button"
                                tabindex="-1"
                                onpointerdown={(e) => onpointerdown(e, part)}
                            >
                                <PartIcon {part} size={44} />
                                <span class="name">{part.name}</span>
                                {#if part.category === 'consumer'}
                                    <span class="rw">{part.consumption}</span>
                                {/if}
                            </div>
                        {/each}
                    </div>
                </section>
            {/if}
        {/each}
        {#if parts.length && !matching.length}
            <p class="empty">No parts match “{query}”</p>
        {/if}
    </div>
</aside>

{#if drag?.moved}
    <div class="ghost" style:left="{drag.x}px" style:top="{drag.y}px">
        <PartIcon part={drag.part} size={20} />
        {drag.part.name}
    </div>
{/if}

<style>
    aside {
        grid-area: parts;
        display: flex;
        flex-direction: column;
        min-height: 0;
        background: var(--panel);
        border-right: 1px solid var(--line);
    }
    .search {
        display: flex;
        align-items: center;
        gap: 8px;
        height: 32px;
        margin: 12px;
        padding: 0 4px 0 8px;
        border: 1px solid var(--line);
        border-radius: var(--radius);
        background: var(--input);
        color: var(--faint);
        transition: border-color 120ms var(--ease);
    }
    .search:focus-within {
        border-color: var(--line-2);
    }
    input {
        flex: 1;
        min-width: 0;
        border: 0;
        background: none;
        outline: none;
        color: var(--text);
    }
    input::placeholder {
        color: var(--faint);
    }
    kbd {
        display: grid;
        place-items: center;
        min-width: 20px;
        height: 20px;
        padding: 0 4px;
        border: 1px solid var(--line-2);
        border-bottom-width: 2px;
        border-radius: var(--radius-sm);
        font: 12px var(--font-num);
        color: var(--faint);
    }
    .list {
        overflow: auto;
        padding: 0 12px 16px;
    }
    section + section {
        margin-top: 20px;
    }
    h4 {
        display: flex;
        justify-content: space-between;
        padding: 0 4px 8px;
        font-size: 12px;
        font-weight: 500;
        color: var(--faint);
    }
    h4 span {
        font: 12px var(--font-num);
    }
    .grid {
        display: grid;
        grid-template-columns: 1fr 1fr;
        gap: 4px;
    }
    .item {
        position: relative;
        display: flex;
        flex-direction: column;
        align-items: center;
        gap: 8px;
        height: 108px;
        padding: 12px 8px;
        border: 1px solid transparent;
        border-radius: var(--radius);
        background: var(--input);
        color: var(--dim);
        cursor: grab;
        transition:
            background-color 120ms var(--ease),
            border-color 120ms var(--ease),
            color 120ms var(--ease);
    }
    .item:hover {
        border-color: var(--line-2);
        background: var(--panel-2);
        color: var(--text);
    }
    .item :global(img),
    .item :global(svg) {
        flex: none;
        transition: transform 180ms var(--ease);
    }
    .item:hover :global(img) {
        transform: translateY(-2px);
    }
    .name {
        display: -webkit-box;
        overflow: hidden;
        font-size: 12px;
        line-height: 16px;
        text-align: center;
        -webkit-line-clamp: 2;
        line-clamp: 2;
        -webkit-box-orient: vertical;
    }
    .rw {
        position: absolute;
        top: 4px;
        right: 8px;
        font: 12px var(--font-num);
        color: var(--faint);
    }
    .rw::after {
        content: ' rW';
    }
    .ghost {
        position: fixed;
        z-index: 10;
        display: flex;
        align-items: center;
        gap: 8px;
        height: 36px;
        padding: 0 12px 0 8px;
        border: 1px solid var(--line-2);
        border-radius: var(--radius);
        background: var(--panel-2);
        box-shadow: 0 8px 24px #0006;
        transform: translate(-50%, -50%);
        pointer-events: none;
        cursor: grabbing;
    }
    .empty {
        padding: 12px 4px;
        color: var(--faint);
    }
</style>
