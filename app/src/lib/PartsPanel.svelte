<script lang="ts">
    import Icon from './Icon.svelte';
    import type { Category, PartInfo } from './catalog';
    import { dragType } from './editor.svelte';
    import { partIcon } from './icons';

    let { parts, error }: { parts: PartInfo[]; error?: string } = $props();

    const groups: [Category, string][] = [
        ['source', 'Sources'],
        ['distribution', 'Distribution'],
        ['consumer', 'Consumers'],
    ];

    let query = $state('');
    let search: HTMLInputElement;

    let matching = $derived.by(() => {
        const q = query.trim().toLowerCase();
        return q ? parts.filter((p) => p.name.toLowerCase().includes(q)) : parts;
    });

    function ondragstart(event: DragEvent, part: PartInfo) {
        event.dataTransfer?.setData(dragType, part.kind);
        if (event.dataTransfer) event.dataTransfer.effectAllowed = 'copy';
    }

    function onkeydown(event: KeyboardEvent) {
        if (event.key === '/' && document.activeElement !== search) {
            event.preventDefault();
            search.focus();
        }
    }
</script>

<svelte:window {onkeydown} />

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
                    {#each items as part (part.kind)}
                        <div
                            class="item"
                            title={part.kind}
                            role="listitem"
                            draggable="true"
                            ondragstart={(e) => ondragstart(e, part)}
                        >
                            <span class="icon"><Icon name={partIcon(part)} size={14} /></span>
                            <span class="name">{part.name}</span>
                            {#if part.category === 'consumer'}
                                <span class="rw">{part.consumption}</span>
                            {/if}
                        </div>
                    {/each}
                </section>
            {/if}
        {/each}
        {#if parts.length && !matching.length}
            <p class="empty">No parts match “{query}”.</p>
        {/if}
    </div>
</aside>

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
        padding: 0 10px;
        border: 1px solid var(--line-2);
        border-radius: var(--radius-sm);
        background: var(--input);
        color: var(--faint);
    }
    .search:focus-within {
        border-color: var(--faint);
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
        font: 11px var(--font-num);
        padding: 0 5px;
        border: 1px solid var(--line-2);
        border-radius: 4px;
    }
    .list {
        overflow: auto;
        padding: 0 8px 12px;
    }
    section {
        margin-top: 10px;
    }
    h4 {
        display: flex;
        justify-content: space-between;
        padding: 6px 8px;
        font-size: 11px;
        font-weight: 500;
        color: var(--faint);
        text-transform: uppercase;
        letter-spacing: 0.06em;
    }
    .item {
        display: flex;
        align-items: center;
        gap: 10px;
        padding: 6px 8px;
        border-radius: var(--radius-sm);
        cursor: grab;
    }
    .item:hover {
        background: var(--panel-2);
    }
    .icon {
        display: grid;
        place-items: center;
        flex: none;
        width: 24px;
        height: 24px;
        border-radius: 6px;
        background: var(--panel-2);
        color: var(--dim);
    }
    .item:hover .icon {
        background: var(--line-2);
        color: var(--text);
    }
    .name {
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }
    .rw {
        flex: none;
        margin-left: auto;
        white-space: nowrap;
        font: 11px var(--font-num);
        color: var(--faint);
    }
    .rw::after {
        content: ' rW';
    }
    .empty {
        padding: 12px 8px;
        color: var(--faint);
    }
</style>
