<script lang="ts">
    export interface MenuItem {
        label: string;
        shortcut?: string;
        danger?: boolean;
        action: () => void;
    }

    let { x, y, items, onclose }: { x: number; y: number; items: MenuItem[]; onclose: () => void } =
        $props();

    let menu: HTMLDivElement;

    function onpointerdown(event: PointerEvent) {
        if (!menu.contains(event.target as Node)) onclose();
    }

    function onkeydown(event: KeyboardEvent) {
        if (event.key === 'Escape') onclose();
    }
</script>

<svelte:window {onpointerdown} {onkeydown} onwheel={onclose} onblur={onclose} />

<div class="menu" role="menu" bind:this={menu} style:left="{x}px" style:top="{y}px">
    {#each items as item (item.label)}
        <button
            role="menuitem"
            class:danger={item.danger}
            onclick={() => {
                item.action();
                onclose();
            }}
        >
            {item.label}
            {#if item.shortcut}<kbd>{item.shortcut}</kbd>{/if}
        </button>
    {/each}
</div>

<style>
    .menu {
        position: fixed;
        z-index: 20;
        min-width: 180px;
        padding: 4px;
        border: 1px solid var(--line-2);
        border-radius: var(--radius-sm);
        background: var(--panel);
        box-shadow: 0 8px 24px #0006;
    }
    button {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 16px;
        width: 100%;
        padding: 6px 8px;
        border: 0;
        border-radius: 4px;
        background: none;
        text-align: left;
        cursor: pointer;
    }
    button:hover {
        background: var(--panel-2);
    }
    button.danger:hover {
        color: var(--bad);
    }
    kbd {
        font: 11px var(--font-num);
        color: var(--faint);
    }
</style>
