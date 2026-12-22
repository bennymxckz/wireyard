<script lang="ts">
    import { invoke } from '@tauri-apps/api/core';
    import { live } from './live.svelte';

    let copied = $state<string>();

    async function copy(what: string, text: (program: string) => string) {
        await navigator.clipboard.writeText(text(await invoke<string>('live_program')));
        copied = what;
        setTimeout(() => (copied = undefined), 1500);
    }

    const claudeCode = (program: string) =>
        `claude mcp add --scope user wireyard -- "${program}" --mcp`;

    const config = (program: string) =>
        JSON.stringify(
            { mcpServers: { wireyard: { command: program, args: ['--mcp'] } } },
            null,
            2,
        );
</script>

<div class="live">
    <div>
        <b>Live AI</b>
        <p>
            {#if live.status === 'off'}
                Lets an AI tool on this computer change the open circuit while you watch. You can
                undo anything it does.
            {:else if live.status === 'waiting'}
                On, waiting for an AI tool
            {:else if live.latest}
                Connected. Last change: {live.latest}
            {:else}
                Connected, no changes yet
            {/if}
        </p>
        {#if live.error}<p class="error">{live.error}</p>{/if}
    </div>
    {#if live.status === 'off'}
        <button class="main" onclick={() => live.start()}>Turn on</button>
    {:else}
        <button onclick={() => live.stop()}>Turn off</button>
    {/if}
</div>

<div class="setup">
    <b>Set up your AI tool once</b>
    <p>It can then also work on circuits saved in Documents/Wireyard.</p>
    <div class="copy">
        <button onclick={() => copy('claude', claudeCode)}>
            {copied === 'claude' ? 'Copied' : 'Copy Claude Code command'}
        </button>
        <button onclick={() => copy('config', config)}>
            {copied === 'config' ? 'Copied' : 'Copy config for other tools'}
        </button>
    </div>
</div>

<style>
    .live {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 20px;
    }
    .setup {
        margin-top: 20px;
    }
    b {
        font-weight: 500;
        color: var(--dim);
    }
    p {
        margin-top: 4px;
        font-size: 12px;
        color: var(--faint);
    }
    .error {
        color: var(--bad);
    }
    .copy {
        display: grid;
        grid-template-columns: 1fr 1fr;
        gap: 8px;
        margin-top: 12px;
    }
    button {
        flex: none;
        height: 32px;
        padding: 0 12px;
        border: 1px solid var(--line-2);
        border-radius: var(--radius);
        background: none;
        color: var(--text);
        cursor: pointer;
        transition: background-color 120ms var(--ease);
    }
    button:hover {
        background: var(--panel-2);
    }
    .main {
        border-color: transparent;
        background: var(--accent);
        color: var(--accent-text);
    }
    .main:hover {
        background: var(--accent-hover);
    }
</style>
