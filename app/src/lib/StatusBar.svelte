<script lang="ts">
    import { editor } from './editor.svelte';
    import { sim } from './sim.svelte';

    // Power produced by sources and used by consumers that are on.
    let totals = $derived.by(() => {
        let generation = 0;
        let draw = 0;
        for (const node of editor.nodes) {
            const spec = editor.spec(node.data.kind);
            const live = sim.snapshot.parts[node.id];
            if (!spec || !live) continue;
            if (spec.category === 'source') {
                for (const value of Object.values(live.outputs)) generation += value;
            } else if (live.on) {
                draw += spec.consumption;
            }
        }
        return { generation, draw };
    });
</script>

<footer>
    <span>Generation <b>{totals.generation} rW</b></span>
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
