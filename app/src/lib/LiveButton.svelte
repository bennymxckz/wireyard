<script lang="ts">
    import { invoke } from '@tauri-apps/api/core';
    import { live } from './live.svelte';

    let button: HTMLButtonElement;
    let panel: HTMLDivElement;
    let copied = $state<string>();

    function place() {
        const { bottom, right } = button.getBoundingClientRect();
        panel.style.top = `${bottom + 8}px`;
        panel.style.right = `${window.innerWidth - right}px`;
    }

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

<button
    class="toggle {live.status}"
    title="Let an AI tool work on this circuit"
    bind:this={button}
    popovertarget="live"
>
    <span class="dot"></span>
    {live.status === 'connected' ? 'AI connected' : 'Live AI'}
</button>

<div id="live" popover bind:this={panel} onbeforetoggle={place}>
    {#if live.status === 'off'}
        <p>
            Lets an AI tool on this computer change the open circuit while you watch. You can undo
            anything it does.
        </p>
        {#if live.error}<p class="error">{live.error}</p>{/if}
        <button class="main" onclick={() => live.start()}>Turn on</button>
    {:else}
        <p>
            {#if live.status === 'waiting'}
                Waiting for an AI tool
            {:else if live.latest}
                Last change: {live.latest}
            {:else}
                Connected, no changes yet
            {/if}
        </p>
        <button class="main" onclick={() => live.stop()}>
            {live.status === 'connected' ? 'Disconnect' : 'Turn off'}
        </button>
    {/if}
    <h4>Set up your AI tool once</h4>
    <p>It can then also work on circuits saved in Documents/Wireyard, without the app.</p>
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
    button {
        height: 32px;
        padding: 0 12px;
        border: 1px solid var(--line-2);
        border-radius: var(--radius);
        background: none;
        color: var(--text);
        cursor: pointer;
        transition:
            background-color 120ms var(--ease),
            color 120ms var(--ease);
    }
    button:hover {
        background: var(--panel-2);
    }
    .toggle {
        display: flex;
        align-items: center;
        gap: 8px;
        border-color: transparent;
        color: var(--dim);
    }
    .toggle:hover,
    .toggle.connected {
        color: var(--text);
    }
    .dot {
        width: 8px;
        height: 8px;
        border: 1.5px solid var(--faint);
        border-radius: 50%;
    }
    .waiting .dot {
        border-color: var(--warn);
    }
    .connected .dot {
        border-color: var(--good);
        background: var(--good);
    }
    [popover] {
        inset: auto;
        width: 304px;
        padding: 16px;
        border: 1px solid var(--line-2);
        border-radius: 12px;
        background: var(--panel);
        color: var(--text);
        box-shadow: 0 8px 24px var(--shadow);
    }
    p {
        margin-bottom: 12px;
        color: var(--dim);
    }
    .error {
        color: var(--bad);
    }
    .main {
        width: 100%;
        border-color: transparent;
        background: var(--accent);
        color: var(--accent-text);
    }
    .main:hover {
        background: var(--accent-hover);
    }
    h4 {
        margin: 16px 0 8px;
        font-size: 12px;
        font-weight: 500;
        color: var(--faint);
    }
    .copy {
        display: grid;
        gap: 8px;
    }
</style>
