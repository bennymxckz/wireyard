<script lang="ts">
    import { Handle, Position, type NodeProps } from '@xyflow/svelte';
    import Icon from './Icon.svelte';
    import { editor, type PartNode } from './editor.svelte';
    import { partIcon } from './icons';
    import { cutReasons, sim } from './sim.svelte';

    let { id, data, selected }: NodeProps<PartNode> = $props();

    let spec = $derived(editor.spec(data.kind));
    let live = $derived(sim.snapshot.parts[id]);
</script>

{#if spec}
    <div class="node" class:selected class:off={live?.on === false}>
        <div class="head">
            <span class="icon"><Icon name={partIcon(spec)} /></span>
            <div class="title">
                <b>{spec.name}</b>
                <small>{id}</small>
            </div>
            {#if live?.on != null}
                <span class="state" class:on={live.on} title={live.on ? 'On' : 'Off'}></span>
            {/if}
        </div>
        <div class="ports">
            <div>
                {#each spec.inputs as name (name)}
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
                {#each spec.outputs as name (name)}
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
        {#if spec.consumption || Object.keys(data.params).length}
            <div class="foot">
                {#if spec.consumption}
                    <span>Uses <b>{spec.consumption} rW</b></span>
                {/if}
                {#each Object.entries(data.params) as [name, value] (name)}
                    <span>{name} <b>{value}</b></span>
                {/each}
            </div>
        {/if}
    </div>
{/if}

<style>
    .node {
        width: 184px;
        background: var(--node);
        border: 1px solid var(--node-line);
        border-radius: var(--radius);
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
    .node.off {
        opacity: 0.8;
    }
    .head {
        display: flex;
        align-items: center;
        gap: 9px;
        padding: 8px 10px;
        background: var(--node-head);
        border-bottom: 1px solid var(--line);
        border-radius: var(--radius) var(--radius) 0 0;
    }
    .icon {
        display: grid;
        place-items: center;
        flex: none;
        width: 26px;
        height: 26px;
        border-radius: 7px;
        background: var(--panel-2);
        color: var(--text);
    }
    .title {
        min-width: 0;
    }
    .title b {
        display: block;
        font-weight: 500;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }
    .title small {
        display: block;
        font: 11px var(--font-num);
        color: var(--faint);
    }
    .state {
        flex: none;
        width: 8px;
        height: 8px;
        margin-left: auto;
        border-radius: 50%;
        background: var(--off, #4a4a50);
    }
    .state.on {
        background: var(--power);
        box-shadow: 0 0 0 3px #ffffff1a;
    }
    .ports {
        display: grid;
        grid-template-columns: 1fr 1fr;
        padding: 5px 0;
    }
    .port {
        position: relative;
        display: flex;
        align-items: center;
        gap: 6px;
        height: 24px;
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
    .foot {
        display: flex;
        flex-wrap: wrap;
        gap: 4px 12px;
        padding: 7px 10px;
        border-top: 1px solid var(--line);
        font-size: 11px;
        color: var(--dim);
    }
    .foot b {
        font: 500 11px var(--font-num);
        color: var(--text);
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
