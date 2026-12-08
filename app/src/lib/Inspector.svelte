<script lang="ts">
    import Icon from './Icon.svelte';
    import { editor } from './editor.svelte';
    import { partIcon } from './icons';
    import { cutReasons, sim } from './sim.svelte';

    let node = $derived(editor.selected);
    let spec = $derived(node && editor.spec(node.data.kind));
    let live = $derived(node && sim.snapshot.parts[node.id]);

    const confidenceLabel = {
        verified: 'Verified in game',
        sourced: 'Sourced',
        unverified: 'Unverified',
    };

    function clamp(value: number, min: number | null, max: number | null) {
        return Math.min(max ?? Infinity, Math.max(min ?? -Infinity, Math.round(value)));
    }

    function set(name: string, value: number) {
        if (!node || !spec || Number.isNaN(value)) return;
        const param = spec.params[name];
        editor.setParam(node.id, name, clamp(value, param.min, param.max));
    }
</script>

<aside>
    {#if node && spec}
        <section class="head">
            <span class="icon"><Icon name={partIcon(spec)} size={18} /></span>
            <div>
                <b>{spec.name}</b>
                <small title={spec.kind}>{node.id}</small>
            </div>
        </section>

        {#if Object.keys(spec.params).length}
            <section>
                <h4>Settings</h4>
                {#each Object.entries(spec.params) as [name, param] (name)}
                    {@const value = node.data.params[name]}
                    <div class="field">
                        <span>{name}</span>
                        <div class="stepper">
                            <button
                                onclick={() => set(name, value - 1)}
                                disabled={value <= (param.min ?? -Infinity)}
                            >
                                −
                            </button>
                            <input
                                type="number"
                                {value}
                                min={param.min}
                                max={param.max}
                                onchange={(e) => set(name, e.currentTarget.valueAsNumber)}
                            />
                            <button
                                onclick={() => set(name, value + 1)}
                                disabled={value >= (param.max ?? Infinity)}
                            >
                                +
                            </button>
                        </div>
                    </div>
                {/each}
            </section>
        {/if}

        <section>
            <h4>Live <span>tick {sim.snapshot.ticks}</span></h4>
            <dl>
                {#each spec.inputs as name (name)}
                    {@const cut = live?.cuts[name]}
                    <dt>{name}</dt>
                    <dd class:cut title={cut ? cutReasons[cut] : undefined}>
                        {cut ? 'cut' : `${live?.inputs[name] ?? 0} rW`}
                    </dd>
                {/each}
                {#each spec.outputs as name (name)}
                    <dt>{name}</dt>
                    <dd>{live?.outputs[name] ?? 0} rW</dd>
                {/each}
                {#if spec.consumption}
                    <dt>uses</dt>
                    <dd>{spec.consumption} rW</dd>
                {/if}
            </dl>
            {#each Object.entries(live?.cuts ?? {}) as [name, cut] (name)}
                <p class="warning">{name}: {cutReasons[cut]}.</p>
            {/each}
        </section>

        <section>
            <h4>Rules</h4>
            <span class="badge {spec.confidence}">{confidenceLabel[spec.confidence]}</span>
            {#if spec.notes}<p class="notes">{spec.notes}</p>{/if}
            {#if spec.source}<p class="source">{spec.source}</p>{/if}
        </section>
    {:else}
        <p class="empty">Select a part to see its settings.</p>
    {/if}
</aside>

<style>
    aside {
        grid-area: inspector;
        overflow: auto;
        background: var(--panel);
        border-left: 1px solid var(--line);
        user-select: text;
    }
    section {
        padding: 14px 16px;
        border-bottom: 1px solid var(--line);
    }
    .head {
        display: flex;
        align-items: center;
        gap: 10px;
    }
    .icon {
        display: grid;
        place-items: center;
        width: 34px;
        height: 34px;
        border-radius: 9px;
        background: var(--panel-2);
    }
    .head b {
        display: block;
        font-size: 14px;
        font-weight: 600;
    }
    .head small {
        font: 11px var(--font-num);
        color: var(--faint);
    }
    h4 {
        display: flex;
        justify-content: space-between;
        margin-bottom: 10px;
        font-size: 11px;
        font-weight: 500;
        color: var(--faint);
        text-transform: uppercase;
        letter-spacing: 0.06em;
    }
    h4 span {
        font: 11px var(--font-num);
        text-transform: none;
        letter-spacing: 0;
    }
    .field {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 10px;
        color: var(--dim);
    }
    .field + .field {
        margin-top: 8px;
    }
    .stepper {
        display: flex;
        align-items: center;
        height: 30px;
        border: 1px solid var(--line-2);
        border-radius: var(--radius-sm);
        background: var(--input);
    }
    .stepper button {
        width: 28px;
        height: 100%;
        border: 0;
        background: none;
        color: var(--dim);
        font-size: 15px;
        cursor: pointer;
    }
    .stepper button:hover:not(:disabled) {
        color: var(--text);
    }
    .stepper button:disabled {
        opacity: 0.35;
        cursor: default;
    }
    .stepper input {
        width: 64px;
        border: 0;
        background: none;
        outline: none;
        text-align: center;
        font: 500 13px var(--font-num);
        appearance: textfield;
    }
    .stepper input::-webkit-inner-spin-button {
        appearance: none;
    }
    dl {
        display: grid;
        grid-template-columns: 1fr auto;
        row-gap: 8px;
    }
    dt {
        color: var(--dim);
    }
    dd {
        font: 500 12px var(--font-num);
        text-align: right;
    }
    dd.cut,
    .warning {
        color: var(--warn);
    }
    .warning {
        margin-top: 10px;
        line-height: 1.5;
    }
    .badge {
        display: inline-block;
        padding: 3px 8px;
        border-radius: 99px;
        background: var(--panel-2);
        color: var(--dim);
        font-size: 12px;
    }
    .badge.verified {
        color: var(--text);
    }
    .badge.unverified {
        color: var(--warn);
    }
    .notes,
    .source {
        margin-top: 10px;
        line-height: 1.55;
        color: var(--dim);
    }
    .source {
        font-size: 12px;
        color: var(--faint);
        word-break: break-all;
    }
    .empty {
        padding: 16px;
        color: var(--faint);
    }
</style>
