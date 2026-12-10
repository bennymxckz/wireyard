<script lang="ts">
    import Icon from './Icon.svelte';
    import { nodeStyles, settings } from './settings.svelte';

    let dialog: HTMLDialogElement;

    $effect(() => {
        if (settings.open) dialog.showModal();
        else dialog.close();
    });
</script>

<dialog
    bind:this={dialog}
    onclose={() => (settings.open = false)}
    onclick={(e) => {
        if (e.target === dialog) settings.open = false;
    }}
>
    <header>
        <h2>Settings</h2>
        <button class="close" aria-label="Close" onclick={() => (settings.open = false)}>
            <Icon name="close" size={15} />
        </button>
    </header>

    <section>
        <h3>Canvas</h3>
        <fieldset>
            <legend>Node design</legend>
            <div class="options">
                {#each nodeStyles as style (style.id)}
                    <label class:chosen={settings.nodeStyle === style.id}>
                        <input
                            type="radio"
                            name="node-style"
                            value={style.id}
                            checked={settings.nodeStyle === style.id}
                            onchange={() => (settings.nodeStyle = style.id)}
                        />
                        <b>{style.name}</b>
                        <span>{style.note}</span>
                    </label>
                {/each}
            </div>
        </fieldset>
    </section>
</dialog>

<style>
    dialog {
        width: 440px;
        margin: auto;
        padding: 0;
        color: var(--text);
        background: var(--panel);
        border: 1px solid var(--line-2);
        border-radius: 12px;
        box-shadow: 0 24px 60px #0008;
    }
    dialog::backdrop {
        background: #0009;
    }
    header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 14px 16px;
        border-bottom: 1px solid var(--line);
    }
    h2 {
        font-size: 14px;
        font-weight: 600;
    }
    .close {
        display: grid;
        place-items: center;
        width: 26px;
        height: 26px;
        color: var(--dim);
        background: none;
        border: none;
        border-radius: var(--radius-sm);
        cursor: pointer;
    }
    .close:hover {
        color: var(--text);
        background: var(--panel-2);
    }
    section {
        padding: 14px 16px 18px;
    }
    h3 {
        margin-bottom: 10px;
        font-size: 11px;
        font-weight: 500;
        color: var(--faint);
        text-transform: uppercase;
        letter-spacing: 0.06em;
    }
    fieldset {
        border: none;
    }
    legend {
        margin-bottom: 8px;
        color: var(--dim);
    }
    .options {
        display: grid;
        grid-template-columns: 1fr 1fr;
        gap: 8px;
    }
    label {
        display: flex;
        flex-direction: column;
        gap: 2px;
        padding: 10px 12px;
        background: var(--panel-2);
        border: 1px solid var(--line-2);
        border-radius: var(--radius);
        cursor: pointer;
    }
    label:hover {
        border-color: var(--faint);
    }
    label.chosen {
        border-color: var(--accent);
    }
    label:has(input:focus-visible) {
        outline: 2px solid var(--accent);
        outline-offset: 2px;
    }
    input {
        position: absolute;
        opacity: 0;
        pointer-events: none;
    }
    label b {
        font-weight: 500;
    }
    label span {
        font-size: 11.5px;
        color: var(--faint);
    }
</style>
