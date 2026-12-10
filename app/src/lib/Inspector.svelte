<script lang="ts">
    import { isToggle } from './catalog';
    import { editor } from './editor.svelte';
    import PartIcon from './PartIcon.svelte';
    import { cutReasons, sim } from './sim.svelte';

    let node = $derived(editor.selected);
    let spec = $derived(node && editor.spec(node.data.kind));
    let live = $derived(node && sim.snapshot.parts[node.id]);

    const confidenceLabel = {
        verified: 'Verified in game',
        sourced: 'Sourced',
        unverified: 'Unverified',
    };

    const categoryLabel = {
        source: 'Source',
        distribution: 'Distribution',
        logic: 'Logic',
        consumer: 'Consumer',
    };

    // The one figure that says most about the part right now.
    let reading = $derived.by(() => {
        if (!spec || !live) return;
        if (spec.battery && live.charge != null) {
            const share = live.charge / spec.battery.capacity;
            return { value: Math.floor(share * 100), unit: '%', label: 'charged', share };
        }
        if (spec.category === 'consumer') {
            const value = Math.max(0, ...Object.values(live.inputs));
            const share = spec.consumption ? Math.min(1, value / spec.consumption) : undefined;
            return { value, unit: 'rW', label: `in of ${spec.consumption} rW needed`, share };
        }
        const value = Object.values(live.outputs).reduce((a, b) => a + b, 0);
        return { value, unit: 'rW', label: 'out' };
    });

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
            <div class="picture" class:off={live?.on === false}>
                <PartIcon part={spec} size={80} />
            </div>
            <b>{editor.label(node.id, node.data.kind)}</b>
            <small>{node.id} · {categoryLabel[spec.category]}</small>
            {#if reading}
                <div class="reading" class:live={reading.value > 0 && reading.unit === 'rW'}>
                    <span class="figure">{reading.value}<small>{reading.unit}</small></span>
                    <span class="label">{reading.label}</span>
                </div>
                {#if reading.share !== undefined}
                    <div class="meter"><span style:transform="scaleX({reading.share})"></span></div>
                {/if}
            {/if}
        </section>

        {#if Object.keys(spec.params).length}
            <section>
                <h4>Settings</h4>
                {#each Object.entries(spec.params) as [name, param] (name)}
                    {@const value = node.data.params[name]}
                    <div class="field">
                        <span>{name}</span>
                        {#if isToggle(param)}
                            <button
                                class="toggle"
                                role="switch"
                                aria-checked={value === 1}
                                aria-label={name}
                                onclick={() => set(name, 1 - value)}
                            ></button>
                        {:else}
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
                        {/if}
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
                    <dd
                        class:cut
                        class:live={!cut && live?.inputs[name]}
                        title={cut ? cutReasons[cut] : undefined}
                    >
                        {cut ? 'cut' : `${live?.inputs[name] ?? 0} rW`}
                    </dd>
                {/each}
                {#each spec.outputs as name (name)}
                    <dt>{name}</dt>
                    <dd class:live={live?.outputs[name]}>{live?.outputs[name] ?? 0} rW</dd>
                {/each}
                {#if spec.battery && live?.charge != null}
                    <dt>charge</dt>
                    <dd>{Math.floor(live.charge)} / {spec.battery.capacity} rW·min</dd>
                {/if}
                {#if spec.consumption}
                    <dt>uses</dt>
                    <dd>{spec.consumption} rW</dd>
                {/if}
            </dl>
            {#each Object.entries(live?.cuts ?? {}) as [name, cut] (name)}
                <p class="warning">{name}: {cutReasons[cut]}</p>
            {/each}
        </section>

        <section>
            <h4>Rules</h4>
            <span class="confidence {spec.confidence}">{confidenceLabel[spec.confidence]}</span>
            {#if spec.notes}<p class="notes">{spec.notes}</p>{/if}
            {#if spec.source}<p class="source">{spec.source}</p>{/if}
        </section>
    {:else}
        <p class="empty">Select a part to see its settings and live readings</p>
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
        padding: 16px;
        border-bottom: 1px solid var(--line);
    }
    .head {
        padding-bottom: 20px;
    }
    .picture {
        display: grid;
        place-items: center;
        height: 128px;
        margin-bottom: 16px;
        border: 1px solid var(--line);
        border-radius: var(--radius);
        background: radial-gradient(circle at 50% 60%, var(--panel-2), var(--input) 70%);
    }
    .picture.off :global(img) {
        filter: saturate(0.4) brightness(0.8);
    }
    .head > b {
        display: block;
        font-size: 16px;
        font-weight: 500;
    }
    .head > small {
        display: block;
        margin-top: 4px;
        font-size: 12px;
        color: var(--faint);
    }
    .reading {
        display: flex;
        align-items: baseline;
        gap: 8px;
        margin-top: 16px;
    }
    .figure {
        font: 500 32px/1 var(--font-num);
        font-variant-numeric: tabular-nums;
    }
    .reading.live .figure {
        color: var(--power);
    }
    .figure small {
        margin-left: 4px;
        font-size: 14px;
        color: var(--faint);
    }
    .label {
        color: var(--dim);
    }
    .meter {
        height: 4px;
        margin-top: 12px;
        border-radius: 2px;
        background: var(--input);
        overflow: hidden;
    }
    .meter span {
        display: block;
        height: 100%;
        border-radius: 2px;
        background: var(--power);
        transform-origin: left;
        transition: transform 300ms var(--ease);
    }
    h4 {
        display: flex;
        justify-content: space-between;
        margin-bottom: 12px;
        font-size: 12px;
        font-weight: 500;
        color: var(--faint);
    }
    h4 span {
        font: 12px var(--font-num);
        font-variant-numeric: tabular-nums;
    }
    .field {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 12px;
        color: var(--dim);
    }
    .field + .field {
        margin-top: 8px;
    }
    .toggle {
        position: relative;
        width: 36px;
        height: 20px;
        border: 1px solid var(--line-2);
        border-radius: 10px;
        background: var(--input);
        cursor: pointer;
        transition:
            background-color 150ms var(--ease),
            border-color 150ms var(--ease);
    }
    .toggle::after {
        content: '';
        position: absolute;
        top: 3px;
        left: 3px;
        width: 12px;
        height: 12px;
        border-radius: 50%;
        background: var(--faint);
        transition:
            transform 150ms var(--ease),
            background-color 150ms var(--ease);
    }
    .toggle[aria-checked='true'] {
        border-color: var(--accent);
        background: var(--accent);
    }
    .toggle[aria-checked='true']::after {
        background: var(--accent-text);
        transform: translateX(16px);
    }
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
    dl {
        display: grid;
        grid-template-columns: 1fr auto;
        row-gap: 8px;
    }
    dt {
        color: var(--dim);
    }
    dd {
        font: 12px var(--font-num);
        font-variant-numeric: tabular-nums;
        text-align: right;
        color: var(--faint);
    }
    dd.live {
        color: var(--power);
    }
    dd.cut,
    .warning {
        color: var(--bad);
    }
    .warning {
        margin-top: 12px;
        line-height: 1.5;
    }
    .confidence {
        display: flex;
        align-items: center;
        gap: 8px;
        color: var(--dim);
    }
    .confidence::before {
        content: '';
        width: 6px;
        height: 6px;
        border-radius: 50%;
        background: var(--faint);
    }
    .confidence.verified::before {
        background: var(--good);
    }
    .confidence.unverified::before {
        background: none;
        box-shadow: inset 0 0 0 1px var(--faint);
    }
    .notes,
    .source {
        margin-top: 12px;
        line-height: 1.5;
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
