<script lang="ts">
    import type { ParamSpec } from './catalog';
    import { editor } from './editor.svelte';

    interface Props {
        part: string;
        name: string;
        param: ParamSpec;
        value: number;
    }

    let { part, name, param, value }: Props = $props();

    let min = $derived(param.min ?? -Infinity);
    let max = $derived(param.max ?? Infinity);
    /** What's in the field while typing, which may be only half a number. */
    let typed = $state<string>();

    function type(input: HTMLInputElement) {
        if (input.valueAsNumber > max) input.value = String(max);
        typed = input.value;
        if (Number.isNaN(input.valueAsNumber)) return;
        editor.typeParam(part, name, Math.max(min, Math.round(input.valueAsNumber)));
    }

    function finish() {
        typed = undefined;
        editor.doneTyping();
    }
</script>

<div class="stepper">
    <button onclick={() => editor.setParam(part, name, value - 1)} disabled={value <= min}>
        −
    </button>
    <input
        type="number"
        aria-label={name}
        value={typed ?? value}
        min={param.min}
        max={param.max}
        oninput={(e) => type(e.currentTarget)}
        onblur={finish}
        onkeydown={(e) => e.key === 'Enter' && e.currentTarget.blur()}
    />
    <button onclick={() => editor.setParam(part, name, value + 1)} disabled={value >= max}>
        +
    </button>
</div>

<style>
    .stepper {
        display: flex;
        align-items: center;
        height: 32px;
        border: 1px solid var(--line);
        border-radius: var(--radius);
        background: var(--input);
    }
    .stepper button {
        width: 28px;
        height: 100%;
        border: 0;
        background: none;
        color: var(--faint);
        font-size: 16px;
        cursor: pointer;
        transition: color 120ms var(--ease);
    }
    .stepper button:hover:not(:disabled) {
        color: var(--text);
    }
    .stepper button:disabled {
        opacity: 0.4;
        cursor: default;
    }
    .stepper input {
        width: 64px;
        border: 0;
        background: none;
        outline: none;
        text-align: center;
        font: 13px var(--font-num);
        font-variant-numeric: tabular-nums;
        appearance: textfield;
    }
    .stepper input::-webkit-inner-spin-button {
        appearance: none;
    }
</style>
