<script lang="ts">
    import { editor } from './editor.svelte';
    import { settings } from './settings.svelte';

    let { onclose }: { onclose: () => void } = $props();

    // The settings cover the canvas, so the time only counts once they're closed.
    $effect(() => {
        if (settings.open) return;
        const timer = setTimeout(onclose, 8000);
        return () => clearTimeout(timer);
    });
</script>

<div role="status">
    Moved parts to make room
    <button onclick={() => editor.undo()}>Undo</button>
</div>

<style>
    div {
        position: absolute;
        z-index: 10;
        bottom: 16px;
        left: 50%;
        display: flex;
        align-items: center;
        gap: 12px;
        padding: 4px 4px 4px 16px;
        transform: translateX(-50%);
        border: 1px solid var(--line-2);
        border-radius: var(--radius);
        background: var(--panel);
        box-shadow: 0 8px 24px var(--shadow);
        color: var(--dim);
        white-space: nowrap;
    }
    button {
        height: 32px;
        padding: 0 12px;
        border: 0;
        border-radius: var(--radius-sm);
        background: none;
        color: var(--text);
        font-weight: 500;
        cursor: pointer;
        transition: background-color 120ms var(--ease);
    }
    button:hover {
        background: var(--panel-2);
    }
</style>
