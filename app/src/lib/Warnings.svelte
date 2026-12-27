<script lang="ts">
    import { useSvelteFlow } from '@xyflow/svelte';
    import { editor } from './editor.svelte';
    import { cutReasons, sim, type Warning } from './sim.svelte';

    const { fitView } = useSvelteFlow();

    let warnings = $derived(sim.snapshot.warnings);

    function describe(warning: Warning): string {
        switch (warning.kind) {
            case 'cut':
                return `${warning.input}: ${cutReasons[warning.reason]}`;
            case 'underpowered':
                return `Gets ${warning.gets} rW but needs ${warning.needs} rW`;
            case 'overloaded':
                return `Set to ${warning.amount} rW but only gets ${warning.gets} rW`;
            case 'unpowered':
                return 'No power reaches it';
        }
    }

    function label(id: string): string {
        const node = editor.nodes.find((n) => n.id === id);
        return node ? editor.label(id, node.data.kind) : id;
    }

    function show(id: string) {
        editor.select(id);
        fitView({ nodes: [{ id }], maxZoom: 1, duration: 300 });
    }
</script>

<section data-tour="warnings">
    <h4>Warnings <span>{warnings.length}</span></h4>
    {#if warnings.length}
        <ul>
            {#each warnings as warning (JSON.stringify(warning))}
                <li>
                    <button class={warning.kind} onclick={() => show(warning.part)}>
                        <b>{label(warning.part)}</b>
                        {describe(warning)}
                    </button>
                </li>
            {/each}
        </ul>
    {/if}
</section>

<style>
    section {
        display: flex;
        flex-direction: column;
        flex: none;
        max-height: 40%;
        background: var(--panel);
        border-left: 1px solid var(--line);
        border-top: 1px solid var(--line);
    }
    h4 {
        display: flex;
        justify-content: space-between;
        padding: 12px 16px;
        font-size: 12px;
        font-weight: 500;
        color: var(--faint);
    }
    h4 span {
        font: 12px var(--font-num);
        font-variant-numeric: tabular-nums;
    }
    ul {
        overflow: auto;
        padding: 0 8px 8px;
        list-style: none;
    }
    button {
        position: relative;
        width: 100%;
        padding: 8px 8px 8px 24px;
        border: 0;
        border-radius: 6px;
        background: none;
        color: var(--dim);
        font-size: 12px;
        text-align: left;
        cursor: pointer;
        transition: background-color 120ms var(--ease);
    }
    button:hover {
        background: var(--panel-2);
    }
    button::before {
        content: '';
        position: absolute;
        top: 14px;
        left: 8px;
        width: 6px;
        height: 6px;
        border-radius: 50%;
        background: var(--warn);
    }
    button.cut::before {
        background: var(--bad);
    }
    b {
        display: block;
        font-size: 13px;
        font-weight: 500;
        color: var(--text);
    }
</style>
