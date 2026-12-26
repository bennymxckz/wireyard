<script lang="ts">
    import { Handle, Position, type NodeProps } from '@xyflow/svelte';
    import PartIcon from './PartIcon.svelte';
    import { choiceName, isToggle } from './catalog';
    import type { PartNode } from './editor.svelte';
    import { live as ai } from './live.svelte';
    import { isPowered } from './power.svelte';
    import { getRunning } from './running';
    import { settings } from './settings.svelte';
    import { cutReasons } from './sim.svelte';

    let { id, data, selected }: NodeProps<PartNode> = $props();

    const { editor, sim, power, traces } = getRunning();

    let spec = $derived(editor.spec(data.kind));
    let live = $derived(sim.snapshot.parts[id]);
    let origin = $derived(power.origins.get(id));
    let change = $derived(ai.changes.get(id));

    /** Gives a port the colour of its wire, if that wire has one. */
    function trace(port: string): string | undefined {
        const colour = traces.ports.get(`${id}.${port}`);
        return colour && `--trace: ${colour}`;
    }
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
    {#if spec?.control === 'button'}
        <button class="press nodrag" disabled={live?.on} onclick={() => sim.press(id)}>
            Press
        </button>
    {:else if spec?.control === 'shake'}
        <button class="press nodrag" onclick={() => sim.press(id)}>Shake</button>
    {:else if spec?.control === 'ring'}
        <button class="press nodrag" onclick={() => sim.press(id)}>Set off alarm</button>
    {:else if spec?.control === 'change'}
        <button class="press nodrag" onclick={() => sim.press(id)}>Change items</button>
    {:else if spec?.control === 'hit'}
        <button class="press nodrag" disabled={!live?.on} onclick={() => sim.press(id)}>
            Knock down
        </button>
    {:else if spec?.control === 'switch'}
        <button class="press nodrag" onclick={() => sim.flip(id)}>
            {live?.on ? 'Turn off' : 'Turn on'}
        </button>
    {:else if spec?.control === 'detect'}
        <button class="press nodrag" onclick={() => sim.flip(id)}>
            {live?.on ? 'Stop detecting' : 'Detect'}
        </button>
    {:else if spec?.control === 'target'}
        <button
            class="press nodrag"
            onclick={() => editor.setParam(id, 'target', data.params.target ? 0 : 1)}
        >
            {data.params.target ? 'Lose target' : 'Spot target'}
        </button>
    {:else if spec?.control === 'stand'}
        <button class="press nodrag" onclick={() => sim.flip(id)}>
            {live?.on ? 'Step off' : 'Step on'}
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
    {:else if live?.fuel != null}
        <div class="sub">
            <span>Fuel <b>{live.fuel}</b></span>
        </div>
    {:else if live?.count != null}
        <div class="sub">
            <span>
                Count <b>{live.count} / {data.params.target ?? spec?.params.target?.default}</b>
            </span>
        </div>
    {:else if spec?.consumption || params.length}
        <div class="sub">
            {#if spec?.consumption}
                <span>Uses <b>{spec.consumption} rW</b></span>
            {/if}
            {#each params as [name, value] (name)}
                <span>{name} <b>{choiceName(spec?.params[name], value) ?? value}</b></span>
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
                        style={trace(name)}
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
                        style={trace(name)}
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
        class:powered={isPowered(live)}
        style:--flow={origin ? `var(--${origin})` : undefined}
        style:--ring={traces.parts.get(id)}
        class:traced={traces.parts.has(id)}
        class:on={live?.on}
        class:off={live?.on === false}
        class:changed={change}
        class:added={change?.added}
        style:--delay={change && `${change.delay}ms`}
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
        border-radius: var(--radius-node);
        box-shadow: 0 4px 12px var(--shadow);
        transition: border-color 120ms var(--ease);
    }
    /* A part with long wires takes their colour, so the two can be matched. */
    .node.traced {
        border-color: color-mix(in srgb, var(--ring) 45%, transparent);
    }
    .node.powered {
        --lit: var(--ring, var(--flow, var(--power)));
        border-color: color-mix(in srgb, var(--lit) 40%, transparent);
    }
    /* Two bright heads with fading tails chase round a powered part. */
    .node.powered::after {
        content: '';
        position: absolute;
        inset: -2px;
        padding: 2.5px;
        border-radius: calc(var(--radius-node) + 1px);
        background: conic-gradient(
            from var(--spin),
            transparent 0turn,
            var(--lit) 0.3turn,
            color-mix(in srgb, var(--lit) 50%, var(--glow)) 0.36turn,
            transparent 0.36turn 0.5turn,
            var(--lit) 0.8turn,
            color-mix(in srgb, var(--lit) 50%, var(--glow)) 0.86turn,
            transparent 0.86turn
        );
        mask:
            linear-gradient(#000 0 0) content-box exclude,
            linear-gradient(#000 0 0);
        animation: spin 2.4s linear infinite;
        pointer-events: none;
    }
    @keyframes spin {
        to {
            --spin: 1turn;
        }
    }
    /* An AI tool just added or changed the part. */
    .node.changed {
        outline: 2px solid transparent;
        outline-offset: 4px;
        animation: highlight 1.2s var(--ease) var(--delay);
    }
    .node.added {
        animation:
            appear 240ms var(--ease) var(--delay) backwards,
            highlight 1.2s var(--ease) var(--delay);
    }
    @keyframes highlight {
        from {
            outline-color: var(--accent);
        }
    }
    @media (prefers-reduced-motion: reduce) {
        .node.powered::after,
        .node.changed {
            animation: none;
        }
    }
    .node.selected {
        border-color: var(--selected);
    }
    .pic {
        display: grid;
        place-items: center;
        background: var(--input);
        transition: border-color 180ms var(--ease);
    }
    .pic :global(img) {
        transition: filter 180ms var(--ease);
    }
    .node.off .pic :global(img) {
        filter: saturate(0.4) brightness(0.8);
    }
    .state {
        flex: none;
        width: 8px;
        height: 8px;
        border-radius: 50%;
        background: var(--wire-off);
    }
    .node.on .state {
        background: var(--flow, var(--power));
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
        gap: 0 12px;
        font-size: 12px;
        color: var(--faint);
    }
    .sub b {
        font: 400 12px var(--font-num);
        font-variant-numeric: tabular-nums;
        color: var(--dim);
    }

    .badge {
        width: 172px;
        margin-top: 28px;
        padding: 36px 0 4px;
    }
    .badge .pic {
        position: absolute;
        z-index: 1;
        top: -28px;
        left: 50%;
        width: 60px;
        height: 52px;
        transform: translateX(-50%);
        border: 1px solid var(--node-line);
        border-radius: var(--radius-node);
    }
    .badge.on .pic {
        border-color: color-mix(in srgb, var(--flow, var(--power)) 30%, transparent);
    }
    .badge .state {
        position: absolute;
        top: 12px;
        right: 12px;
    }
    .badge .name {
        padding: 0 12px;
        text-align: center;
    }
    .badge .sub {
        justify-content: center;
        padding: 0 12px;
    }

    .card {
        width: 176px;
    }
    .card .pic {
        position: relative;
        height: 88px;
        border-bottom: 1px solid var(--line);
        border-radius: 11px 11px 0 0;
    }
    .card.on .pic {
        border-bottom-color: color-mix(in srgb, var(--flow, var(--power)) 30%, transparent);
    }
    .card .state {
        position: absolute;
        top: 12px;
        right: 12px;
    }
    .card .name {
        padding: 8px 12px 0;
    }
    .card .sub {
        justify-content: space-between;
        margin-top: 4px;
        padding: 8px 12px;
        border-top: 1px solid var(--line);
    }

    .tile {
        display: flex;
        width: 240px;
    }
    .tile .pic {
        flex: none;
        width: 72px;
        border-right: 1px solid var(--line);
        border-radius: 11px 0 0 11px;
    }
    .tile.on .pic {
        border-right-color: color-mix(in srgb, var(--flow, var(--power)) 30%, transparent);
    }
    .tile .body {
        flex: 1;
        min-width: 0;
        padding: 8px 0;
    }
    .tile .top {
        padding: 0 12px 4px;
    }
    .tile .sub {
        padding: 4px 12px 0;
    }
    .tile .port :global(.svelte-flow__handle-left) {
        left: -73px;
    }

    .backdrop {
        width: 200px;
        min-height: 120px;
    }
    .backdrop .pic {
        position: absolute;
        inset: 0;
        place-items: center end;
        padding-right: 8px;
        background: none;
        border-radius: 11px;
        overflow: hidden;
        opacity: 0.45;
        transition: opacity 180ms var(--ease);
    }
    .backdrop.on .pic {
        opacity: 0.7;
    }
    .backdrop .pic::after {
        content: '';
        position: absolute;
        inset: 0;
        background: linear-gradient(
            90deg,
            var(--node) 25%,
            color-mix(in srgb, var(--node) 70%, transparent) 60%,
            transparent
        );
    }
    .backdrop .content {
        position: relative;
        padding: 12px 0 4px;
    }
    .backdrop .top,
    .backdrop .sub {
        padding: 0 12px;
    }
    .backdrop .sub {
        margin-top: 4px;
    }
    .backdrop .ports {
        border-top-color: transparent;
    }

    .press {
        display: block;
        height: 24px;
        margin: 8px auto 0;
        padding: 0 12px;
        font-size: 12px;
        background: var(--panel-2);
        border: 1px solid var(--line-2);
        border-radius: 6px;
        cursor: pointer;
        transition:
            border-color 120ms var(--ease),
            transform 120ms var(--ease);
    }
    .press:hover:not(:disabled) {
        border-color: var(--faint);
    }
    .press:active:not(:disabled) {
        transform: scale(0.97);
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
        gap: 8px;
        height: 24px;
        padding: 0 12px;
        font-size: 12px;
        color: var(--dim);
    }
    .port.out {
        justify-content: flex-end;
    }
    .value {
        font: 12px var(--font-num);
        font-variant-numeric: tabular-nums;
        color: var(--flow, var(--power));
    }
    .value.zero {
        color: var(--faint);
    }
    .port.cut,
    .port.cut .value {
        color: var(--bad);
    }
    .node :global(.svelte-flow__handle) {
        z-index: 1;
        width: 10px;
        height: 10px;
        background: var(--node);
        border: 1.5px solid var(--wire-off);
        transition: border-color 120ms var(--ease);
    }
    .node :global(.svelte-flow__handle.live) {
        background: var(--flow, var(--power));
        border-color: var(--flow, var(--power));
    }
    .node :global(.svelte-flow__handle[style*='--trace']) {
        border-color: var(--trace);
        border-width: 2.5px;
    }
    .node :global(.svelte-flow__handle:hover) {
        border-color: var(--text);
    }
</style>
