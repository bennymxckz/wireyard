<script lang="ts">
    import { invoke } from '@tauri-apps/api/core';
    import { onMount } from 'svelte';
    import { live } from './live.svelte';

    let program = $state('wireyard');
    let copied = $state<string>();

    let setups = $derived([
        {
            client: 'Claude Code',
            text: `claude mcp add --scope user wireyard -- "${program}" --mcp`,
        },
        {
            client: 'Other clients',
            text: `{
  "mcpServers": {
    "wireyard": { "command": ${JSON.stringify(program)}, "args": ["--mcp"] }
  }
}`,
        },
    ]);

    onMount(async () => {
        program = await invoke<string>('live_program');
    });

    async function copy({ client, text }: { client: string; text: string }) {
        await navigator.clipboard.writeText(text);
        copied = client;
        setTimeout(() => (copied = undefined), 1500);
    }
</script>

<div class="live">
    <div>
        <b id="mcp-server">MCP server</b>
        <p>Lets connected tools edit the open circuit. You can undo their changes.</p>
        {#if live.status !== 'off'}
            <p class="status {live.status}">
                {#if live.status === 'waiting'}
                    Waiting for a connection
                {:else if live.latest}
                    Last change: {live.latest}
                {:else}
                    Connected, no changes yet
                {/if}
            </p>
        {/if}
        {#if live.error}<p class="error">{live.error}</p>{/if}
    </div>
    <button
        class="switch"
        role="switch"
        aria-checked={live.status !== 'off'}
        aria-labelledby="mcp-server"
        onclick={() => (live.status === 'off' ? live.start() : live.stop())}
    ></button>
</div>

<b>Set up</b>
<p>
    You only do this once. Circuits saved in Documents/Wireyard work even while the server is off.
</p>
{#each setups as setup (setup.client)}
    <h4>{setup.client}</h4>
    <div class="code">
        <pre>{setup.text}</pre>
        <button class="copy" onclick={() => copy(setup)}>
            {copied === setup.client ? 'Copied' : 'Copy'}
        </button>
    </div>
{/each}

<style>
    b {
        font-weight: 500;
    }
    p {
        margin-top: 4px;
        font-size: 12px;
        color: var(--faint);
    }
    .live {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 24px;
        margin-bottom: 20px;
        padding-bottom: 20px;
        border-bottom: 1px solid var(--line);
    }
    .status {
        display: flex;
        align-items: center;
        gap: 8px;
        margin-top: 8px;
        color: var(--dim);
    }
    .status::before {
        content: '';
        flex: none;
        width: 6px;
        height: 6px;
        border-radius: 50%;
        background: var(--warn);
    }
    .status.connected::before {
        background: var(--good);
    }
    .error {
        color: var(--bad);
    }
    .switch {
        flex: none;
        width: 36px;
        height: 20px;
        padding: 2px;
        border: 0;
        border-radius: 10px;
        background: var(--wire-off);
        cursor: pointer;
        transition: background-color 120ms var(--ease);
    }
    .switch::before {
        content: '';
        display: block;
        width: 16px;
        height: 16px;
        border-radius: 50%;
        background: var(--panel);
        transition: transform 120ms var(--ease);
    }
    .switch[aria-checked='true'] {
        background: var(--accent);
    }
    .switch[aria-checked='true']::before {
        transform: translateX(16px);
    }
    h4 {
        margin: 16px 0 8px;
        font-size: 13px;
        font-weight: 400;
        color: var(--dim);
    }
    .code {
        display: flex;
        align-items: flex-start;
        gap: 12px;
        padding: 8px 8px 8px 12px;
        background: var(--input);
        border: 1px solid var(--line);
        border-radius: var(--radius);
    }
    pre {
        flex: 1;
        min-width: 0;
        padding: 4px 0;
        font: 12px/20px var(--font-num);
        color: var(--dim);
        white-space: pre-wrap;
        overflow-wrap: anywhere;
        user-select: text;
    }
    .copy {
        flex: none;
        height: 28px;
        min-width: 64px;
        padding: 0 12px;
        border: 1px solid var(--line-2);
        border-radius: 6px;
        background: none;
        cursor: pointer;
        transition: background-color 120ms var(--ease);
    }
    .copy:hover {
        background: var(--panel-2);
    }
</style>
