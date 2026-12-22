<script lang="ts">
    import Icon from './Icon.svelte';
    import LiveSettings from './LiveSettings.svelte';
    import { nodeStyles, settings, themes } from './settings.svelte';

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
            <Icon name="close" />
        </button>
    </header>

    <section>
        <h3>Appearance</h3>
        <fieldset>
            <legend>Theme</legend>
            <div class="options themes">
                {#each themes as theme (theme.id)}
                    <label class:chosen={settings.theme === theme.id}>
                        <input
                            type="radio"
                            name="theme"
                            value={theme.id}
                            checked={settings.theme === theme.id}
                            onchange={() => (settings.theme = theme.id)}
                        />
                        <b>{theme.name}</b>
                    </label>
                {/each}
            </div>
        </fieldset>
    </section>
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
    <section>
        <h3>AI tools</h3>
        <LiveSettings />
    </section>
</dialog>

<style>
    dialog {
        width: 448px;
        margin: auto;
        padding: 0;
        color: var(--text);
        background: var(--panel);
        border: 1px solid var(--line-2);
        border-radius: 16px;
        box-shadow: 0 24px 64px var(--shadow);
    }
    dialog[open] {
        animation: open 220ms var(--ease);
    }
    @keyframes open {
        from {
            opacity: 0;
            transform: translateY(8px);
        }
    }
    dialog::backdrop {
        background: #0009;
    }
    header {
        display: flex;
        align-items: center;
        justify-content: space-between;
        padding: 12px 12px 12px 20px;
        border-bottom: 1px solid var(--line);
    }
    h2 {
        font-size: 14px;
        font-weight: 500;
    }
    .close {
        display: grid;
        place-items: center;
        width: 32px;
        height: 32px;
        color: var(--faint);
        background: none;
        border: none;
        border-radius: var(--radius);
        cursor: pointer;
        transition:
            background-color 120ms var(--ease),
            color 120ms var(--ease);
    }
    .close:hover {
        color: var(--text);
        background: var(--panel-2);
    }
    section {
        padding: 20px;
    }
    section + section {
        border-top: 1px solid var(--line);
    }
    h3 {
        margin-bottom: 12px;
        font-size: 12px;
        font-weight: 500;
        color: var(--faint);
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
    .themes {
        grid-template-columns: repeat(3, 1fr);
    }
    label {
        display: flex;
        flex-direction: column;
        gap: 4px;
        padding: 12px;
        background: var(--input);
        border: 1px solid var(--line);
        border-radius: var(--radius);
        cursor: pointer;
        transition:
            border-color 120ms var(--ease),
            background-color 120ms var(--ease);
    }
    label:hover {
        border-color: var(--line-2);
    }
    label.chosen {
        background: var(--panel-2);
        border-color: var(--selected);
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
        font-size: 12px;
        color: var(--faint);
    }
</style>
