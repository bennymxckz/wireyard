<script lang="ts">
    import ExampleMap from './ExampleMap.svelte';
    import { phone } from './screen.svelte';
    import { tour } from './tour.svelte';

    let dialog: HTMLDialogElement;

    $effect(() => {
        if (tour.offered) dialog.showModal();
        else dialog.close();
    });

    // Keeps the editor's shortcuts, such as Space to play, from working underneath.
    function onkeydown(event: KeyboardEvent) {
        const ctrl = event.ctrlKey || event.metaKey;
        if (event.key === 'F5' || (ctrl && event.key.toLowerCase() === 'r')) return;
        event.stopPropagation();
    }
</script>

<dialog
    bind:this={dialog}
    aria-labelledby="tour-offer"
    onclose={() => tour.offered && tour.decline()}
    {onkeydown}
>
    {#if tour.offered}
        {#if tour.example}
            <div class="map"><ExampleMap example={tour.example} /></div>
        {/if}
        <div class="text">
            <h2 id="tour-offer">New to Wireyard?</h2>
            <p>
                {phone.current
                    ? 'See how a circuit works and how to build it in game.'
                    : 'Build your first circuit step by step, and see how everything works along the way.'}
            </p>
            <div class="actions">
                <button class="start" onclick={() => tour.start()}>Start the walkthrough</button>
                <button onclick={() => tour.decline()}>Skip</button>
            </div>
        </div>
    {/if}
</dialog>

<style>
    dialog {
        width: min(464px, 100vw - 32px);
        max-height: calc(100dvh - 32px);
        margin: auto;
        padding: 0;
        color: var(--text);
        background: var(--panel);
        border: 1px solid var(--line-2);
        border-radius: 16px;
        box-shadow: 0 24px 64px var(--shadow);
        overflow: auto;
    }
    dialog::backdrop {
        background: #0009;
    }
    .map {
        height: 176px;
        padding: 16px;
        background: radial-gradient(var(--grid) 0.75px, transparent 1px) center / 16px 16px
            var(--app);
        border-bottom: 1px solid var(--line);
    }
    .text {
        padding: 24px;
    }
    h2 {
        font-size: 20px;
        font-weight: 500;
        line-height: 28px;
    }
    p {
        margin-top: 8px;
        font-size: 14px;
        line-height: 20px;
        color: var(--dim);
    }
    .actions {
        display: flex;
        gap: 8px;
        margin-top: 24px;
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
    .start {
        flex: 1;
        border-color: transparent;
        background: var(--accent);
        color: var(--accent-text);
    }
    .start:hover {
        background: var(--accent-hover);
    }
    @media (max-height: 480px) {
        .map {
            display: none;
        }
    }
    @media (max-width: 720px), (max-height: 480px) {
        button {
            height: 48px;
        }
    }
</style>
