<script lang="ts">
    import { picture } from './catalog';
    import type { NodeStyle } from './settings.svelte';

    let { design, powered }: { design: NodeStyle; powered: boolean } = $props();
</script>

<!-- A small still of `PartNode`, on a wire that has power if the design is in use. -->
<div class="canvas" class:powered aria-hidden="true">
    <div class="part {design}">
        <div class="pic"><img src={picture('auto_turret')} alt="" draggable="false" /></div>
        <div class="body">
            <div class="name">Auto Turret</div>
            <div class="ports">in 11</div>
        </div>
    </div>
</div>

<style>
    .canvas {
        --wire: var(--wire-off);
        display: grid;
        place-items: center;
        height: 128px;
        overflow: hidden;
        background: radial-gradient(var(--grid) 1px, transparent 1px) 0 0 / 16px 16px var(--app);
    }
    .powered {
        --wire: var(--generated);
    }
    .part {
        position: relative;
        width: 128px;
        background: var(--node);
        border: 1px solid var(--node-line);
        border-radius: 8px;
        font-size: 12px;
        line-height: 16px;
    }
    .powered .part {
        border-color: color-mix(in srgb, var(--wire) 60%, transparent);
    }
    .pic {
        display: grid;
        place-items: center;
        background: var(--input);
    }
    img {
        display: block;
        width: 40px;
        height: 40px;
        object-fit: contain;
    }
    .canvas:not(.powered) img {
        filter: saturate(0.4) brightness(0.8);
    }
    .name {
        padding: 4px 8px;
        font-weight: 500;
    }
    .ports {
        position: relative;
        padding: 4px 8px;
        border-top: 1px solid var(--line);
        font: 11px/16px var(--font-num);
        color: var(--faint);
    }
    .powered .ports {
        color: var(--wire);
    }
    .ports::before {
        content: '';
        position: absolute;
        top: 11px;
        right: 100%;
        width: 100%;
        height: 2px;
        background: var(--wire);
    }
    .ports::after {
        content: '';
        position: absolute;
        top: 8px;
        left: -4px;
        width: 8px;
        height: 8px;
        border-radius: 50%;
        background: var(--wire);
    }

    .badge {
        margin-top: 20px;
        padding-top: 24px;
        text-align: center;
    }
    .badge .pic {
        position: absolute;
        top: -20px;
        left: 50%;
        width: 48px;
        height: 44px;
        border: 1px solid var(--node-line);
        border-radius: 8px;
        transform: translateX(-50%);
    }
    .badge .ports {
        text-align: left;
    }
    .card .pic {
        height: 52px;
        border-bottom: 1px solid var(--line);
        border-radius: 7px 7px 0 0;
    }
    .tile {
        display: flex;
        width: 168px;
    }
    .tile .pic {
        width: 52px;
        border-right: 1px solid var(--line);
        border-radius: 7px 0 0 7px;
    }
    .tile .body {
        flex: 1;
    }
    .tile .ports::before {
        right: calc(100% + 52px);
    }
    .tile .ports::after {
        left: -56px;
    }
    .backdrop {
        width: 144px;
    }
    .backdrop .pic {
        position: absolute;
        inset: 0 4px 0 auto;
        background: none;
        opacity: 0.5;
    }
    .backdrop img {
        width: 64px;
        height: 64px;
    }
    .backdrop .name {
        padding-bottom: 28px;
    }
    .backdrop .body {
        position: relative;
    }
</style>
