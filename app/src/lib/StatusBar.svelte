<script lang="ts">
    import { editor } from './editor.svelte';
    import { sim } from './sim.svelte';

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
    <span title="Power made by generators, turbines and panels">
        Generation <b>{totals.generation} rW</b>
    </span>
    {#if totals.batteries}
        <span title="Power batteries give out from their charge, and power going in to charge them">
            Batteries <b>{totals.stored} rW</b> out · <b>{totals.charging} rW</b> in
        </span>
    {/if}
    <span>Draw <b>{totals.draw} rW</b></span>
    {#if sim.errors.length}
        <span class="error" title={sim.errors.join('\n')}>{sim.errors[0]}</span>
    {:else if sim.snapshot.settled}
        <span class="settled">Settled</span>
    {:else}
        <span>Changing</span>
    {/if}
    <span class="right">{editor.nodes.length} parts · {editor.edges.length} wires</span>
    {#if editor.catalog}<span class="ruleset">{editor.catalog.ruleset}</span>{/if}
</footer>

<style>
    footer {
        grid-area: status;
        display: flex;
        align-items: center;
        gap: 18px;
        padding: 0 12px;
        background: var(--panel);
        border-top: 1px solid var(--line);
        color: var(--dim);
        font-size: 12px;
        white-space: nowrap;
    }
    b {
        font: 500 11.5px var(--font-num);
        color: var(--text);
    }
    .settled {
        color: var(--text);
    }
    .error {
        overflow: hidden;
        text-overflow: ellipsis;
        color: var(--bad);
    }
    .right {
        margin-left: auto;
    }
    .ruleset {
        font: 11.5px var(--font-num);
    }
</style>
