<script lang="ts">
    let {
        checked,
        labelledby,
        onclick,
    }: { checked: boolean; labelledby: string; onclick: () => void } = $props();
</script>

<button role="switch" aria-checked={checked} aria-labelledby={labelledby} {onclick}></button>

<style>
    button {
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
    button::before {
        content: '';
        display: block;
        width: 16px;
        height: 16px;
        border-radius: 50%;
        background: var(--panel);
        transition: transform 120ms var(--ease);
    }
    button[aria-checked='true'] {
        background: var(--accent);
    }
    button[aria-checked='true']::before {
        transform: translateX(16px);
    }
</style>
