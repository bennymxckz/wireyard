<script lang="ts">
    import { untrack } from 'svelte';
    import GuideMap from './GuideMap.svelte';
    import Icon from './Icon.svelte';
    import PartIcon from './PartIcon.svelte';
    import { circuitDocument } from './document.svelte';
    import { editor } from './editor.svelte';
    import { guide } from './guide.svelte';

    let dialog: HTMLDialogElement;
    let nextButton = $state<HTMLButtonElement>();

    let next = $derived(guide.steps[guide.done + 1]);

    $effect(() => {
        if (guide.open) {
            dialog.showModal();
            untrack(() => nextButton?.focus());
        } else {
            dialog.close();
        }
    });

    // An AI tool can change the circuit while this is open.
    $effect(() => {
        if (guide.open && guide.outdated) guide.reload();
    });

    function spec(part: string) {
        return editor.spec(guide.kind(part));
    }

    // Keeps the editor's shortcuts, such as Space to play, from working underneath.
    function onkeydown(event: KeyboardEvent) {
        const ctrl = event.ctrlKey || event.metaKey;
        if (event.key === 'F5' || (ctrl && event.key.toLowerCase() === 'r')) return;
        event.stopPropagation();
        if (event.key === 'ArrowRight' && next) guide.next();
        if (event.key === 'ArrowLeft') guide.back();
    }
</script>

{#snippet end(port: { part: string; name: string })}
    {@const part = spec(port.part)}
    <div class="end">
        {#if part}<PartIcon {part} size={40} />{/if}
        <div>
            <small>{guide.numbers.get(port.part)} {part?.name}</small>
            <span class="port">{port.name}</span>
        </div>
    </div>
{/snippet}

<dialog bind:this={dialog} aria-labelledby="guide" onclose={() => (guide.open = false)} {onkeydown}>
    {#if guide.open}
        <div class="page">
            <header>
                <h2 id="guide">Build {circuitDocument.title}</h2>
                {#if guide.current}
                    <span class="count"><b>{guide.done + 1}</b>/{guide.steps.length}</span>
                {/if}
                <button class="close" aria-label="Close" onclick={() => (guide.open = false)}>
                    <Icon name="close" />
                </button>
            </header>

            {#if guide.current}
                {@const { part, wires } = guide.current}
                {@const info = spec(part)}
                <GuideMap />
                <div class="step">
                    <section class="place">
                        <span class="picture">
                            {#if info}<PartIcon part={info} size={88} />{/if}
                        </span>
                        <div>
                            <small>Place part {guide.done + 1}</small>
                            <h3>{info?.name}</h3>
                            {#each guide.settings(part) as { before, value, after } (before)}
                                <p>{before}<b>{value}</b>{after}</p>
                            {/each}
                        </div>
                    </section>
                    <section>
                        <small>Connect</small>
                        {#each wires as wire (wire)}
                            <div class="wire">
                                {@render end(wire.from)}
                                <span class="arrow">→</span>
                                {@render end(wire.to)}
                            </div>
                        {:else}
                            <p class="none">Nothing to connect yet.</p>
                        {/each}
                    </section>
                </div>
            {:else}
                <div class="bring">
                    <h3>What to bring</h3>
                    <ul>
                        {#each guide.kinds as [kind, count] (kind)}
                            {@const info = editor.spec(kind)}
                            <li>
                                {#if info}<PartIcon part={info} size={40} />{/if}
                                <span class="amount">{count}</span>
                                {info?.name}
                            </li>
                        {/each}
                    </ul>
                </div>
            {/if}

            <footer>
                {#if guide.current}
                    <button onclick={() => guide.back()}>Back</button>
                {/if}
                <button class="next" bind:this={nextButton} onclick={() => guide.next()}>
                    {guide.current ? (next ? 'Done, next part' : 'Finish') : 'Start building'}
                </button>
                {#if guide.current && next}
                    <span>Next: {spec(next.part)?.name}</span>
                {/if}
            </footer>
        </div>
    {/if}
</dialog>

<style>
    dialog {
        width: 100vw;
        height: 100dvh;
        max-width: none;
        max-height: none;
        border: 0;
        color: var(--text);
        background: var(--app);
    }
    .page {
        display: grid;
        grid-template-rows: auto auto 1fr auto;
        gap: 24px;
        max-width: 1168px;
        height: 100%;
        margin: 0 auto;
        padding: 24px;
    }
    header {
        display: flex;
        align-items: center;
        gap: 16px;
    }
    h2 {
        margin-right: auto;
        font-size: 20px;
        font-weight: 500;
    }
    .count {
        font: 14px var(--font-num);
        color: var(--dim);
    }
    .count b {
        font-weight: 500;
        color: var(--generated);
    }
    button {
        height: 40px;
        padding: 0 20px;
        border: 1px solid var(--line-2);
        border-radius: var(--radius);
        background: none;
        font-size: 14px;
        font-weight: 500;
        cursor: pointer;
        transition: background-color 120ms var(--ease);
    }
    button:hover {
        background: var(--panel-2);
    }
    .close {
        display: grid;
        place-items: center;
        width: 32px;
        height: 32px;
        padding: 0;
        border: 0;
        color: var(--faint);
    }
    .close:hover {
        color: var(--text);
    }
    .next {
        border-color: transparent;
        background: var(--accent);
        color: var(--accent-text);
    }
    .next:hover {
        background: var(--accent-hover);
    }
    small {
        display: block;
        font-size: 13px;
        color: var(--dim);
    }
    h3 {
        font-size: 24px;
        font-weight: 500;
        line-height: 32px;
    }
    .step {
        display: grid;
        grid-template-columns: 1fr 1fr;
        align-content: start;
        gap: 48px;
        padding-top: 8px;
        overflow: auto;
    }
    .place {
        display: flex;
        gap: 24px;
    }
    .picture {
        display: grid;
        place-items: center;
        flex: none;
        width: 112px;
        height: 112px;
        background: var(--panel);
        border: 1px solid var(--line);
        border-radius: 16px;
    }
    .place p {
        margin-top: 8px;
        font-size: 16px;
        color: var(--dim);
    }
    .place b {
        font: 500 20px var(--font-num);
        color: var(--generated);
    }
    .wire {
        display: grid;
        grid-template-columns: 1fr 24px 1fr;
        align-items: center;
        gap: 12px;
        margin-top: 12px;
        padding-top: 12px;
        border-top: 1px solid var(--line);
    }
    .end {
        display: flex;
        align-items: center;
        gap: 12px;
        min-width: 0;
    }
    .port {
        font-size: 16px;
        font-weight: 500;
    }
    .arrow {
        color: var(--faint);
    }
    .none {
        margin-top: 12px;
        padding-top: 12px;
        border-top: 1px solid var(--line);
        color: var(--dim);
    }
    .bring {
        grid-row: 2 / 4;
        min-height: 0;
        overflow: auto;
    }
    ul {
        display: grid;
        grid-template-columns: repeat(auto-fill, minmax(300px, 1fr));
        gap: 0 32px;
        margin-top: 16px;
        list-style: none;
    }
    li {
        display: flex;
        align-items: center;
        gap: 12px;
        height: 64px;
        border-top: 1px solid var(--line);
        font-size: 14px;
    }
    .amount {
        min-width: 24px;
        font: 500 16px var(--font-num);
        text-align: right;
    }
    footer {
        display: flex;
        align-items: center;
        gap: 12px;
        grid-row: 4;
        padding-top: 16px;
        border-top: 1px solid var(--line);
    }
    footer span {
        margin-left: auto;
        color: var(--dim);
    }
    @media (max-width: 720px), (max-height: 480px) {
        .page {
            gap: 16px;
            padding: 16px;
        }
        h2 {
            overflow: hidden;
            font-size: 16px;
            text-overflow: ellipsis;
            white-space: nowrap;
        }
        .step {
            grid-template-columns: 1fr;
            gap: 24px;
            padding-top: 0;
        }
        .place {
            gap: 16px;
        }
        .picture {
            width: 104px;
            height: 104px;
        }
        footer button {
            height: 48px;
        }
        .next {
            flex: 1;
        }
        footer span {
            display: none;
        }
    }
    /* A phone on its side: the map goes next to the step. */
    @media (max-height: 480px) {
        .page {
            grid-template-rows: auto 1fr auto;
            grid-template-columns: 1fr 1fr;
            gap: 12px 16px;
        }
        .picture {
            display: none;
        }
        header,
        .bring,
        footer {
            grid-column: 1 / -1;
        }
        .bring {
            grid-row: 2;
        }
        footer {
            grid-row: 3;
        }
    }
</style>
