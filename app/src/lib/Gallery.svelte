<script lang="ts">
    import { SvelteFlowProvider } from '@xyflow/svelte';
    import ExampleCanvas from './ExampleCanvas.svelte';
    import ExampleMap from './ExampleMap.svelte';
    import Icon from './Icon.svelte';
    import PartIcon from './PartIcon.svelte';
    import { countKinds } from './catalog';
    import { circuitDocument } from './document.svelte';
    import { editor } from './editor.svelte';
    import { examples, type Example } from './examples.svelte';
    import { guide } from './guide.svelte';
    import { phone } from './screen.svelte';

    let dialog: HTMLDialogElement;

    $effect(() => {
        if (examples.open) dialog.showModal();
        else dialog.close();
    });

    /** Power used with every part on. */
    function used({ circuit }: Example): number {
        return circuit.parts.reduce((sum, p) => sum + (editor.spec(p.kind)?.consumption ?? 0), 0);
    }

    async function open(example: Example): Promise<boolean> {
        if (!(await circuitDocument.openExample(example))) return false;
        examples.open = false;
        return true;
    }

    // Keeps the editor's shortcuts, such as Space to play, from working underneath.
    function onkeydown(event: KeyboardEvent) {
        const ctrl = event.ctrlKey || event.metaKey;
        if (event.key === 'F5' || (ctrl && event.key.toLowerCase() === 'r')) return;
        event.stopPropagation();
    }
</script>

<dialog
    bind:this={dialog}
    aria-labelledby="examples"
    onclose={() => (examples.open = false)}
    {onkeydown}
>
    {#if examples.open}
        {@const shown = examples.shown}
        <header>
            {#if shown}
                <button class="back" onclick={() => (examples.shown = undefined)}>
                    <Icon name="back" /> Examples
                </button>
            {:else}
                <h2 id="examples">Examples</h2>
            {/if}
            <button class="close" aria-label="Close" onclick={() => (examples.open = false)}>
                <Icon name="close" />
            </button>
        </header>

        {#if shown}
            <div class="circuit">
                {#if phone.current}
                    <div class="map"><ExampleMap example={shown} /></div>
                {:else}
                    <SvelteFlowProvider><ExampleCanvas example={shown} /></SvelteFlowProvider>
                {/if}
                <aside>
                    <h2 id="examples">{shown.name}</h2>
                    <p class="about">{shown.about}</p>
                    <div class="actions">
                        <button class="open" onclick={() => open(shown)}>Open a copy</button>
                        <button onclick={async () => (await open(shown)) && guide.start()}>
                            Build guide
                        </button>
                    </div>
                    <p class="used">Uses <b>{used(shown)} rW</b> with everything on</p>
                    <h3>You need</h3>
                    <ul>
                        {#each countKinds(shown.circuit.parts) as [kind, count] (kind)}
                            {@const part = editor.spec(kind)}
                            <li>
                                {#if part}<PartIcon {part} size={28} />{/if}
                                {part?.name}
                                <span class="count">{count}</span>
                            </li>
                        {/each}
                    </ul>
                </aside>
            </div>
        {:else}
            <div class="cards">
                {#each examples.all as example (example.name)}
                    <button class="card" onclick={() => (examples.shown = example)}>
                        <span class="map"><ExampleMap {example} /></span>
                        <b>{example.name}</b>
                        <small>
                            {example.circuit.parts.length} parts · uses {used(example)} rW
                        </small>
                    </button>
                {/each}
            </div>
        {/if}
    {/if}
</dialog>

<style>
    dialog {
        width: 100vw;
        height: 100dvh;
        max-width: none;
        max-height: none;
        border: 0;
        background: var(--app);
        color: var(--text);
    }
    dialog[open] {
        display: grid;
        grid-template-rows: 48px 1fr;
    }
    header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 0 8px 0 16px;
        background: var(--panel);
        border-bottom: 1px solid var(--line);
    }
    h2 {
        font-size: 14px;
        font-weight: 500;
    }
    button {
        cursor: pointer;
        transition:
            background-color 120ms var(--ease),
            border-color 120ms var(--ease),
            color 120ms var(--ease);
    }
    header button {
        display: flex;
        align-items: center;
        justify-content: center;
        gap: 4px;
        min-width: 32px;
        height: 32px;
        border: 0;
        border-radius: 6px;
        background: none;
        color: var(--dim);
    }
    header button:hover {
        background: var(--panel-2);
        color: var(--text);
    }
    .back {
        margin-left: -8px;
        padding: 0 12px 0 4px;
    }
    .map {
        display: block;
        min-width: 0;
        min-height: 0;
        background: radial-gradient(var(--grid) 0.75px, transparent 1px) center / 16px 16px;
    }

    .cards {
        display: grid;
        grid-template-columns: repeat(auto-fill, minmax(min(100%, 320px), 1fr));
        align-content: start;
        gap: 32px 24px;
        width: 100%;
        max-width: 1168px;
        margin: 0 auto;
        padding: 32px 24px;
        overflow: auto;
    }
    .card {
        display: grid;
        border: 0;
        border-radius: 12px;
        background: none;
        text-align: left;
    }
    .card .map {
        height: 176px;
        margin-bottom: 12px;
        padding: 12px;
        border: 1px solid var(--line);
        border-radius: 12px;
        transition: border-color 120ms var(--ease);
    }
    .card:hover .map {
        border-color: var(--line-2);
        background-color: var(--panel);
    }
    .card b {
        font-size: 14px;
        font-weight: 500;
    }
    .card small {
        font-size: 12px;
        color: var(--dim);
    }

    .circuit {
        display: grid;
        grid-template-columns: 1fr 336px;
        min-height: 0;
    }
    .circuit .map {
        padding: 32px;
    }
    aside {
        padding: 24px;
        overflow: auto;
        background: var(--panel);
        border-left: 1px solid var(--line);
    }
    aside h2 {
        font-size: 20px;
        line-height: 28px;
    }
    .about {
        margin-top: 8px;
        font-size: 14px;
        line-height: 20px;
        color: var(--dim);
    }
    .actions {
        display: grid;
        grid-template-columns: 1fr 1fr;
        gap: 8px;
        margin: 24px 0;
    }
    .actions button {
        height: 40px;
        border: 1px solid var(--line-2);
        border-radius: var(--radius);
        background: none;
        font-weight: 500;
    }
    .actions button:hover {
        background: var(--panel-2);
    }
    .actions .open {
        border-color: transparent;
        background: var(--accent);
        color: var(--accent-text);
    }
    .actions .open:hover {
        background: var(--accent-hover);
    }
    .used {
        color: var(--dim);
    }
    .used b {
        font: 13px var(--font-num);
        color: var(--text);
    }
    h3 {
        margin: 24px 0 8px;
        font-size: 13px;
        font-weight: 500;
        color: var(--dim);
    }
    ul {
        list-style: none;
    }
    li {
        display: flex;
        align-items: center;
        gap: 12px;
        height: 40px;
    }
    .count {
        margin-left: auto;
        font-family: var(--font-num);
        color: var(--dim);
    }

    @media (max-width: 720px) {
        .cards {
            padding: 16px;
        }
        header button {
            height: 44px;
            min-width: 44px;
        }
        .circuit {
            display: block;
            overflow: auto;
        }
        .circuit .map {
            height: 240px;
            padding: 16px;
        }
        aside {
            padding: 16px;
            border: 0;
        }
        .actions button {
            height: 48px;
        }
    }
</style>
