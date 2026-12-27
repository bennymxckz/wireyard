<script lang="ts">
    import Icon from './Icon.svelte';
    import { editor } from './editor.svelte';
    import { sim } from './sim.svelte';

    let results = $derived(sim.snapshot.checks);
    let passing = $derived(results.filter((r) => r === true).length);

    const outcomes = {
        pass: 'Passes',
        fail: 'Fails',
        unknown: "This part can't be checked for that",
    };

    function outcome(i: number): keyof typeof outcomes {
        const result = results[i];
        return result == null ? 'unknown' : result ? 'pass' : 'fail';
    }

    function edit(i: number, input: HTMLInputElement) {
        if (!editor.replaceCheck(i, input.value)) input.value = editor.circuit.checks[i];
    }
</script>

{#if editor.circuit.checks.length}
    <section data-tour="checks">
        <h4>Checks <span>{passing}/{editor.circuit.checks.length} pass</span></h4>
        <ul>
            {#each editor.circuit.checks as check, i (check)}
                <li class={outcome(i)} title={outcomes[outcome(i)]}>
                    <input
                        value={check}
                        aria-label="Check"
                        spellcheck="false"
                        onchange={(e) => edit(i, e.currentTarget)}
                    />
                    <button title="Remove check" onclick={() => editor.removeCheck(i)}>
                        <Icon name="close" size={14} />
                    </button>
                </li>
            {/each}
        </ul>
    </section>
{/if}

<style>
    section {
        display: flex;
        flex-direction: column;
        flex: none;
        max-height: 30%;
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
    li {
        display: flex;
        align-items: center;
        gap: 8px;
        height: 32px;
        padding: 0 4px 0 8px;
        border-radius: 6px;
    }
    li:hover,
    li:focus-within {
        background: var(--panel-2);
    }
    li::before {
        content: '';
        flex: none;
        width: 6px;
        height: 6px;
        border-radius: 50%;
        background: var(--faint);
    }
    li.pass::before {
        background: var(--good);
    }
    li.fail::before {
        background: var(--bad);
    }
    input {
        flex: 1;
        min-width: 0;
        border: 0;
        background: none;
        outline: none;
        font: 12px var(--font-num);
        color: var(--dim);
    }
    input:focus {
        color: var(--text);
    }
    button {
        display: grid;
        place-items: center;
        flex: none;
        width: 24px;
        height: 24px;
        border: 0;
        border-radius: var(--radius-sm);
        background: none;
        color: var(--faint);
        cursor: pointer;
        opacity: 0;
    }
    li:hover button,
    button:focus-visible {
        opacity: 1;
    }
    button:hover {
        color: var(--text);
    }
</style>
