<script lang="ts">
    import { Handle, Position, type NodeProps } from '@xyflow/svelte';
    import PartIcon from './PartIcon.svelte';
    import { isToggle } from './catalog';
    import { editor, type PartNode } from './editor.svelte';
    import { settings } from './settings.svelte';
    import { cutReasons, sim } from './sim.svelte';

    let { id, data, selected }: NodeProps<PartNode> = $props();

    let spec = $derived(editor.spec(data.kind));
    let live = $derived(sim.snapshot.parts[id]);
    // On/off settings show as the state dot rather than a number.
    let params = $derived(
        Object.entries(data.params).filter(([name]) => !(spec && isToggle(spec.params[name]))),
    );
</script>

{#snippet picture(size: number)}
    <PartIcon part={spec!} {size} />
{/snippet}

{#snippet dot()}
    {#if live?.on != null}
        <span class="state" title={live.on ? 'On' : 'Off'}></span>
    {/if}
{/snippet}

{#snippet name()}
    <b class="name">{editor.label(id, data.kind)}</b>
{/snippet}

{#snippet controls()}
    {#if spec?.pressable}
        <button class="press nodrag" disabled={live?.on} onclick={() => sim.press(id)}>
            Press
        </button>
    {:else if spec?.flippable}
        <button class="press nodrag" onclick={() => sim.flip(id)}>
            {live?.on ? 'Turn off' : 'Turn on'}
        </button>
    {/if}
{/snippet}

{#snippet meta()}
    {#if spec?.battery && live?.charge != null}
        <div class="sub">
            <span>
                Charge <b>{Math.floor((live.charge / spec.battery.capacity) * 100)}%</b>
            </span>
        </div>
    {:else if spec?.consumption || params.length}
        <div class="sub">
            {#if spec?.consumption}
                <span>Uses <b>{spec.consumption} rW</b></span>
            {/if}
            {#each params as [name, value] (name)}
                <span>{name} <b>{value}</b></span>
            {/each}
        </div>
    {/if}
{/snippet}

{#snippet ports()}
    <div class="ports">
        <div>
            {#each spec?.inputs ?? [] as name (name)}
                {@const value = live?.inputs[name] ?? 0}
                {@const cut = live?.cuts[name]}
                <div class="port" class:cut title={cut ? cutReasons[cut] : undefined}>
                    <Handle
                        type="target"
                        position={Position.Left}
                        id={name}
                        class={value ? 'live' : ''}
                    />
                    {name} <span class="value" class:zero={!value}>{value}</span>
                </div>
            {/each}
        </div>
        <div>
            {#each spec?.outputs ?? [] as name (name)}
                {@const value = live?.outputs[name] ?? 0}
                <div class="port out">
                    <span class="value" class:zero={!value}>{value}</span>
                    {name}
                    <Handle
                        type="source"
                        position={Position.Right}
                        id={name}
                        class={value ? 'live' : ''}
                    />
                </div>
            {/each}
        </div>
    </div>
{/snippet}

{#if spec}
    <div
        class="node {settings.nodeStyle}"
        class:selected
        class:on={live?.on}
        class:off={live?.on === false}
    >
        {#if settings.nodeStyle === 'card'}
            <div class="pic">{@render picture(64)}{@render dot()}</div>
            {@render name()}
            {@render controls()}
            {@render ports()}
            {@render meta()}
        {:else if settings.nodeStyle === 'tile'}
            <div class="pic">{@render picture(52)}</div>
            <div class="body">
                <div class="top">{@render name()}{@render dot()}</div>
                {@render controls()}
                {@render ports()}
                {@render meta()}
            </div>
        {:else if settings.nodeStyle === 'backdrop'}
            <div class="pic">{@render picture(104)}</div>
            <div class="content">
                <div class="top">{@render name()}{@render dot()}</div>
                {@render meta()}
                {@render controls()}
                {@render ports()}
            </div>
        {:else}
            <div class="pic">{@render picture(44)}</div>
            {@render dot()}
            {@render name()}
            {@render controls()}
            {@render meta()}
            {@render ports()}
        {/if}
    </div>
{/if}

<style>
    .node {
        position: relative;
        background: var(--node);
        border: 1px solid var(--node-line);
        border-radius: 10px;
        box-shadow:
            0 1px 0 #0005,
            0 8px 24px #0004;
    }
    .node.selected {
        border-color: var(--accent);
        box-shadow:
            0 0 0 3px #ffffff22,
            0 8px 24px #0004;
    }
    .pic {
        display: grid;
        place-items: center;
        background: var(--panel-2);
        transition:
            border-color 0.2s,
            box-shadow 0.2s;
    }
    .node.off .pic :global(img) {
        filter: saturate(0.4) brightness(0.8);
    }
    .state {
        flex: none;
        width: 8px;
        height: 8px;
        border-radius: 50%;
        background: #4a4a50;
    }
    .node.on .state {
        background: var(--power);
        box-shadow: 0 0 0 3px #ffffff1a;
    }
    .name {
        display: block;
        min-width: 0;
        font-weight: 500;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }
    .top {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 8px;
    }
    .sub {
        display: flex;
        flex-wrap: wrap;
        gap: 0 10px;
        font-size: 11px;
        color: var(--faint);
    }
    .sub b {
        font: 500 11px var(--font-num);
        color: var(--dim);
    }

    .badge {
        width: 172px;
        margin-top: 28px;
        padding: 34px 0 5px;
        border-radius: 14px;
    }
    .badge .pic {
        position: absolute;
        top: -28px;
        left: 50%;
        width: 60px;
        height: 54px;
        transform: translateX(-50%);
        border: 1px solid var(--node-line);
        border-radius: 14px;
    }
    .badge.on .pic {
        border-color: #55555c;
        box-shadow: 0 0 18px #ffffff1f;
    }
    .badge .state {
        position: absolute;
        top: 10px;
        right: 10px;
    }
    .badge .name {
        padding: 0 12px;
        text-align: center;
    }
    .badge .sub {
        justify-content: center;
        margin-top: 1px;
        padding: 0 12px;
    }

    .card {
        width: 176px;
        padding-bottom: 2px;
    }
    .card .pic {
        position: relative;
        height: 92px;
        border-bottom: 1px solid var(--line);
        border-radius: 9px 9px 0 0;
    }
    .card.on .pic {
        box-shadow: inset 0 0 28px #ffffff14;
    }
    .card .state {
        position: absolute;
        top: 10px;
        right: 10px;
    }
    .card .name {
        padding: 9px 12px 0;
    }
    .card .sub {
        justify-content: space-between;
        margin-top: 4px;
        padding: 6px 12px 4px;
        border-top: 1px solid var(--line);
    }

    .tile {
        display: flex;
        width: 236px;
    }
    .tile .pic {
        flex: none;
        width: 72px;
        border-right: 1px solid var(--line);
        border-radius: 9px 0 0 9px;
    }
    .tile.on .pic {
        box-shadow: inset 0 0 22px #ffffff14;
    }
    .tile .body {
        flex: 1;
        min-width: 0;
        padding: 8px 0 6px;
    }
    .tile .top {
        padding: 0 10px 2px;
    }
    .tile .sub {
        padding: 3px 10px 0;
    }
    .tile .port :global(.svelte-flow__handle-left) {
        left: -73px;
    }

    .backdrop {
        width: 196px;
        min-height: 120px;
        overflow: visible;
    }
    .backdrop .pic {
        position: absolute;
        inset: 0;
        place-items: center end;
        padding-right: 6px;
        background: none;
        border-radius: 9px;
        overflow: hidden;
        opacity: 0.45;
    }
    .backdrop.on .pic {
        opacity: 0.7;
    }
    .backdrop .pic::after {
        content: '';
        position: absolute;
        inset: 0;
        background: linear-gradient(90deg, var(--node) 25%, #1f1f22b0 60%, transparent);
    }
    .backdrop .content {
        position: relative;
        padding: 10px 0 5px;
    }
    .backdrop .top,
    .backdrop .sub {
        padding: 0 12px;
    }
    .backdrop .sub {
        margin-top: 2px;
    }
    .backdrop .ports {
        border-top-color: transparent;
    }

    .press {
        display: block;
        margin: 6px auto 0;
        padding: 3px 14px;
        font-size: 11.5px;
        background: var(--panel-2);
        border: 1px solid var(--node-line);
        border-radius: 7px;
        cursor: pointer;
    }
    .press:hover:not(:disabled) {
        border-color: var(--text);
    }
    .press:disabled {
        color: var(--faint);
        cursor: default;
    }
    .ports {
        display: grid;
        grid-template-columns: 1fr 1fr;
        margin-top: 8px;
        padding-top: 4px;
        border-top: 1px solid var(--line);
    }
    .port {
        position: relative;
        display: flex;
        align-items: center;
        gap: 6px;
        height: 22px;
        padding: 0 12px;
        font-size: 11.5px;
        color: var(--dim);
    }
    .port.out {
        justify-content: flex-end;
    }
    .port.cut,
    .port.cut .value {
        color: var(--warn);
    }
    .value {
        font: 11px var(--font-num);
        color: var(--text);
    }
    .value.zero {
        color: var(--faint);
    }
    .node :global(.svelte-flow__handle) {
        width: 10px;
        height: 10px;
        background: var(--node);
        border: 1.5px solid var(--wire-off);
    }
    .node :global(.svelte-flow__handle.live) {
        background: var(--power);
        border-color: var(--power);
    }
    .node :global(.svelte-flow__handle:hover) {
        border-color: var(--text);
    }
</style>
