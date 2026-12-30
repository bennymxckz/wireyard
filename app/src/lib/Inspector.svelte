<script lang="ts">
    import { initialValue, isToggle } from './catalog';
    import { editor } from './editor.svelte';
    import Icon from './Icon.svelte';
    import PartIcon from './PartIcon.svelte';
    import { power } from './power.svelte';
    import { cutReasons, sim } from './sim.svelte';

    let node = $derived(editor.selected);
    let spec = $derived(node && editor.spec(node.data.kind));
    let live = $derived(node && sim.snapshot.parts[node.id]);
    let origin = $derived(node && power.origins.get(node.id));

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

{#snippet pin(check: string)}
    <button
        class="pin"
        title="Check for this: {check}"
        aria-label="Add check {check}"
        onclick={() => editor.addCheck(check)}
    >
        <Icon name="plus" size={14} />
    </button>
{/snippet}

<aside style:--flow={origin ? `var(--${origin})` : undefined}>
    {#if node && spec}
        <section class="head">
            <span class="icon"><PartIcon part={spec} size={32} /></span>
            <div>
                <b>{editor.label(node.id, node.data.kind)}</b>
                <small>{node.id}</small>
            </div>
        </section>

        {#if Object.keys(spec.params).length}
            <section>
                <h4>Settings</h4>
                {#each Object.entries(spec.params) as [name, param] (name)}
                    {@const value = node.data.params[name] ?? initialValue(param)}
                    <div class="field" data-tour="setting-{name}">
                        <span>{name}</span>
                        {#if param.choices?.length}
                            <div class="choices" role="radiogroup" aria-label={name}>
                                {#each param.choices as choice, i (choice.name)}
                                    {@const option = (param.min ?? 0) + i}
                                    <button
                                        role="radio"
                                        aria-checked={value === option}
                                        title={choice.example}
                                        onclick={() => set(name, option)}
                                    >
                                        {choice.name}
                                    </button>
                                {/each}
                            </div>
                        {:else if isToggle(param)}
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
                    {@const example = param.choices?.[value - (param.min ?? 0)]?.example}
                    {#if example}
                        <p class="example">{example}</p>
                    {/if}
                {/each}
            </section>
        {/if}

        <section>
            <h4>Live <span>tick {sim.snapshot.ticks}</span></h4>
            <dl>
                {#if live?.on != null}
                    <dt>state</dt>
                    <dd class:live={live.on}>{live.on ? 'on' : 'off'}</dd>
                    {@render pin(`${node.id} ${live.on ? 'on' : 'off'}`)}
                {/if}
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
                    {@render pin(`${node.id}.${name} = ${live?.inputs[name] ?? 0}`)}
                {/each}
                {#each spec.outputs as name (name)}
                    <dt>{name}</dt>
                    <dd class:live={live?.outputs[name]}>{live?.outputs[name] ?? 0} rW</dd>
                    {@render pin(`${node.id}.${name} = ${live?.outputs[name] ?? 0}`)}
                {/each}
                {#if spec.battery && live?.charge != null}
                    <dt>charge</dt>
                    <dd>{Math.floor(live.charge)} / {spec.battery.capacity} rW·min</dd>
                    {@render pin(`${node.id} charging`)}
                {/if}
                {#if live?.fuel != null}
                    <dt>fuel</dt>
                    <dd>{live.fuel}</dd>
                {/if}
                {#if live?.count != null}
                    <dt>count</dt>
                    <dd>{live.count}</dd>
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
            {#if spec.notes}
                <p class="notes">
                    {#each spec.notes.split('`') as text, i (i)}
                        {#if i % 2}<code>{text}</code>{:else}{text}{/if}
                    {/each}
                </p>
            {/if}
            {#if spec.source}<p class="source">{spec.source}</p>{/if}
        </section>
    {:else}
        <p class="empty">Select a part to see its settings and live readings</p>
    {/if}
</aside>

<style>
    aside {
        flex: 1;
        min-height: 0;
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
        display: flex;
        align-items: center;
        gap: 12px;
    }
    .icon {
        display: grid;
        place-items: center;
        flex: none;
        width: 40px;
        height: 40px;
        border: 1px solid var(--line);
        border-radius: var(--radius);
        background: var(--input);
    }
    .head b {
        display: block;
        font-size: 14px;
        font-weight: 500;
    }
    .head small {
        display: block;
        font: 12px var(--font-num);
        color: var(--faint);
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
    .field + .field,
    .example + .field {
        margin-top: 8px;
    }
    .example {
        margin: 6px 0 0;
        color: var(--faint);
        font-size: 12px;
        line-height: 1.4;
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
    .choices {
        display: flex;
        height: 32px;
        padding: 2px;
        border: 1px solid var(--line);
        border-radius: var(--radius);
        background: var(--input);
    }
    .choices button {
        padding: 0 10px;
        border: 0;
        border-radius: calc(var(--radius) - 3px);
        background: none;
        color: var(--faint);
        font-size: 12px;
        cursor: pointer;
        transition:
            background-color 120ms var(--ease),
            color 120ms var(--ease);
    }
    .choices button:hover {
        color: var(--text);
    }
    .choices button[aria-checked='true'] {
        background: var(--line-2);
        color: var(--text);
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
        grid-template-columns: 1fr auto 20px;
        align-items: center;
        gap: 4px 8px;
    }
    dt {
        grid-column: 1;
        color: var(--dim);
    }
    dd {
        font: 12px var(--font-num);
        font-variant-numeric: tabular-nums;
        text-align: right;
        color: var(--faint);
    }
    .pin {
        display: grid;
        place-items: center;
        width: 20px;
        height: 20px;
        border: 0;
        border-radius: var(--radius-sm);
        background: none;
        color: var(--faint);
        cursor: pointer;
        transition: color 120ms var(--ease);
    }
    .pin:hover {
        background: var(--panel-2);
        color: var(--text);
    }
    dd.live {
        color: var(--flow, var(--power));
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
    code {
        color: var(--text);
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
