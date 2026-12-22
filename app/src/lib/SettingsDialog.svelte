<script lang="ts">
    import AppearanceSettings from './AppearanceSettings.svelte';
    import Icon from './Icon.svelte';
    import McpSettings from './McpSettings.svelte';
    import UpdateSettings from './UpdateSettings.svelte';
    import { live } from './live.svelte';
    import { settings, settingsPages } from './settings.svelte';

    let dialog: HTMLDialogElement;

    $effect(() => {
        if (settings.open) dialog.showModal();
        else dialog.close();
    });
</script>

<dialog
    bind:this={dialog}
    aria-labelledby="settings"
    onclose={() => (settings.open = false)}
    onclick={(e) => {
        if (e.target === dialog) settings.open = false;
    }}
>
    <div class="window">
        <nav>
            <h2 id="settings">Settings</h2>
            {#each settingsPages as page (page.id)}
                <button
                    aria-current={settings.page === page.id ? 'page' : undefined}
                    onclick={() => (settings.page = page.id)}
                >
                    <Icon name={page.icon} />
                    {page.name}
                    {#if page.id === 'mcp' && live.status !== 'off'}
                        <span class="dot {live.status}"></span>
                    {/if}
                </button>
            {/each}
        </nav>
        <section>
            <header>
                <h3>{settingsPages.find((page) => page.id === settings.page)?.name}</h3>
                <button class="close" aria-label="Close" onclick={() => (settings.open = false)}>
                    <Icon name="close" />
                </button>
            </header>
            {#if settings.page === 'appearance'}
                <AppearanceSettings />
            {:else if settings.page === 'mcp'}
                <McpSettings />
            {:else}
                <UpdateSettings />
            {/if}
        </section>
    </div>
</dialog>

<style>
    dialog {
        width: 760px;
        margin: auto;
        padding: 0;
        color: var(--text);
        background: var(--panel);
        border: 1px solid var(--line-2);
        border-radius: 16px;
        box-shadow: 0 24px 64px var(--shadow);
        overflow: hidden;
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
    .window {
        display: grid;
        grid-template-columns: 184px 1fr;
        height: min(544px, 100vh - 48px);
    }
    nav {
        display: flex;
        flex-direction: column;
        gap: 2px;
        padding: 20px 12px;
        background: var(--app);
        border-right: 1px solid var(--line);
    }
    h2,
    h3 {
        font-size: 14px;
        font-weight: 500;
        line-height: 20px;
    }
    h2 {
        padding: 0 8px 12px;
    }
    button {
        border: none;
        border-radius: var(--radius);
        background: none;
        cursor: pointer;
        transition:
            background-color 120ms var(--ease),
            color 120ms var(--ease);
    }
    nav button {
        display: flex;
        align-items: center;
        gap: 8px;
        height: 32px;
        padding: 0 8px;
        color: var(--dim);
    }
    nav button:hover {
        color: var(--text);
    }
    nav button[aria-current] {
        background: var(--panel-2);
        color: var(--text);
    }
    .dot {
        width: 6px;
        height: 6px;
        margin-left: auto;
        border-radius: 50%;
        background: var(--warn);
    }
    .dot.connected {
        background: var(--good);
    }
    section {
        min-width: 0;
        padding: 0 24px 24px;
        overflow-y: auto;
    }
    header {
        position: sticky;
        z-index: 1;
        top: 0;
        display: flex;
        align-items: center;
        justify-content: space-between;
        margin-right: -12px;
        padding: 12px 0;
        background: var(--panel);
    }
    .close {
        display: grid;
        place-items: center;
        width: 32px;
        height: 32px;
        color: var(--faint);
    }
    .close:hover {
        color: var(--text);
        background: var(--panel-2);
    }
</style>
