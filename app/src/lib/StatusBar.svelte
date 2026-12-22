<script lang="ts">
    import { editor } from './editor.svelte';
    import { live } from './live.svelte';
    import { settings } from './settings.svelte';
    import { sim } from './sim.svelte';
    import { updates } from './updates.svelte';

    // Batteries only give out what they stored, so they're counted apart from
    // the sources that make power.
    let totals = $derived.by(() => {
        let generation = 0;
        let draw = 0;
        let batteries = 0;
        let stored = 0;
        let charging = 0;
        for (const node of editor.nodes) {
            const spec = editor.spec(node.data.kind);
            const live = sim.snapshot.parts[node.id];
            if (!spec || !live) continue;
            if (spec.battery) {
                batteries += 1;
                stored += live.outputs.out ?? 0;
                if ((live.charge ?? 0) < spec.battery.capacity) charging += live.inputs.in ?? 0;
            } else if (spec.category === 'source') {
                for (const value of Object.values(live.outputs)) generation += value;
            } else if (live.on) {
                draw += spec.consumption;
            }
        }
        return { generation, draw, batteries, stored, charging };
    });
</script>

<footer>
    {#if sim.errors.length}
        <span class="state error" title={sim.errors.join('\n')}>{sim.errors[0]}</span>
    {:else if sim.snapshot.settled}
        <span class="state settled">Settled</span>
    {:else}
        <span class="state changing">Changing</span>
    {/if}
    <span title="Power made by generators, turbines and panels">
        Generated <b>{totals.generation}</b> rW
    </span>
    {#if totals.batteries}
        <span
            title="{totals.stored} rW given out from batteries, {totals.charging} rW going in to charge them"
        >
            Batteries <b>{totals.stored}</b> rW
        </span>
    {/if}
    <span title="Power used by parts that are on">Used <b>{totals.draw}</b> rW</span>
    <span class="right">{editor.nodes.length} parts · {editor.edges.length} wires</span>
    {#if editor.catalog}<span class="ruleset">{editor.catalog.ruleset}</span>{/if}
    {#if updates.available}
        <button class="update" title="Open the download page" onclick={() => updates.download()}>
            Wireyard {updates.available} is out
        </button>
    {/if}
    {#if live.status !== 'off'}
        <button
            class="state {live.status === 'connected' ? 'settled' : 'changing'}"
            title="MCP settings"
            onclick={() => {
                settings.page = 'mcp';
                settings.open = true;
            }}
        >
            {live.status === 'connected' ? 'MCP connected' : 'MCP waiting'}
        </button>
    {/if}
</footer>

<style>
    footer {
        grid-area: status;
        display: flex;
        align-items: center;
        gap: 20px;
        padding: 0 16px;
        background: var(--panel);
        border-top: 1px solid var(--line);
        color: var(--faint);
        font-size: 12px;
        white-space: nowrap;
    }
    b {
        font: 400 12px var(--font-num);
        font-variant-numeric: tabular-nums;
        color: var(--text);
    }
    .state {
        display: flex;
        align-items: center;
        gap: 8px;
        color: var(--dim);
    }
    .state::before {
        content: '';
        flex: none;
        width: 6px;
        height: 6px;
        border-radius: 50%;
        background: var(--faint);
    }
    .state.settled::before {
        background: var(--good);
    }
    .state.changing::before {
        background: var(--power);
    }
    .state.error {
        min-width: 0;
        overflow: hidden;
        text-overflow: ellipsis;
        color: var(--bad);
    }
    .state.error::before {
        background: var(--bad);
    }
    .right {
        margin-left: auto;
        font-variant-numeric: tabular-nums;
    }
    button {
        height: 100%;
        padding: 0;
        border: 0;
        background: none;
        font-size: 12px;
        cursor: pointer;
    }
    button:hover {
        color: var(--text);
    }
    .update {
        color: var(--generated);
    }
    .ruleset {
        font: 12px var(--font-num);
    }
</style>
