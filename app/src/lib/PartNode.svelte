<script lang="ts">
    import { Handle, Position, type NodeProps } from '@xyflow/svelte';
    import PartIcon from './PartIcon.svelte';
    import { isToggle } from './catalog';
    import { editor, type PartNode } from './editor.svelte';
    import { cutReasons, sim } from './sim.svelte';

    let { id, data, selected }: NodeProps<PartNode> = $props();

    let spec = $derived(editor.spec(data.kind));
    let live = $derived(sim.snapshot.parts[id]);
    // On/off settings show as the state dot rather than a number.
    let params = $derived(
        Object.entries(data.params).filter(([name]) => !(spec && isToggle(spec.params[name]))),
    );
</script>

{#if spec}
    <div class="node" class:selected class:on={live?.on} class:off={live?.on === false}>
        <div class="badge"><PartIcon part={spec} size={44} /></div>
        {#if live?.on != null}
            <span class="state" title={live.on ? 'On' : 'Off'}></span>
        {/if}
        <b class="name">{editor.label(id, data.kind)}</b>
        {#if spec.pressable}
            <button class="press nodrag" disabled={live?.on} onclick={() => sim.press(id)}>
                Press
            </button>
        {:else if spec.flippable}
            <button class="press nodrag" onclick={() => sim.flip(id)}>
                {live?.on ? 'Turn off' : 'Turn on'}
            </button>
        {/if}
        {#if spec.battery && live?.charge != null}
            <div class="sub">
                <span>
                    Charge <b>{Math.floor((live.charge / spec.battery.capacity) * 100)}%</b>
                </span>
            </div>
        {:else if spec.consumption || params.length}
            <div class="sub">
                {#if spec.consumption}
                    <span>Uses <b>{spec.consumption} rW</b></span>
                {/if}
                {#each params as [name, value] (name)}
                    <span>{name} <b>{value}</b></span>
                {/each}
            </div>
        {/if}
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
    </div>
{/if}

<style>
    .node {
        position: relative;
        width: 172px;
        margin-top: 28px;
        padding: 34px 0 5px;
        background: var(--node);
        border: 1px solid var(--node-line);
        border-radius: 14px;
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
    .badge {
        position: absolute;
        top: -28px;
        left: 50%;
        display: grid;
        place-items: center;
        width: 60px;
        height: 54px;
        transform: translateX(-50%);
        background: var(--panel-2);
        border: 1px solid var(--node-line);
        border-radius: 14px;
        transition:
            border-color 0.2s,
            box-shadow 0.2s;
    }
    .node.on .badge {
        border-color: #55555c;
        box-shadow: 0 0 18px #ffffff1f;
    }
    .node.off .badge :global(img) {
        filter: saturate(0.4) brightness(0.8);
    }
    .state {
        position: absolute;
        top: 10px;
        right: 10px;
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
        padding: 0 12px;
        font-weight: 500;
        text-align: center;
        white-space: nowrap;
        overflow: hidden;
        text-overflow: ellipsis;
    }
    .sub {
        display: flex;
        flex-wrap: wrap;
        justify-content: center;
        gap: 0 10px;
        margin-top: 1px;
        padding: 0 12px;
        font-size: 11px;
        color: var(--faint);
    }
    .sub b {
        font: 500 11px var(--font-num);
        color: var(--dim);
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
