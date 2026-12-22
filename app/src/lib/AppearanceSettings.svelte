<script lang="ts">
    import PartPreview from './PartPreview.svelte';
    import { nodeStyles, settings, themes } from './settings.svelte';
</script>

<div class="theme" role="radiogroup" aria-labelledby="theme">
    <div>
        <b id="theme">Theme</b>
        <p>System follows your computer</p>
    </div>
    <div class="segments">
        {#each themes as theme (theme.id)}
            <label>
                <input type="radio" name="theme" value={theme.id} bind:group={settings.theme} />
                {theme.name}
            </label>
        {/each}
    </div>
</div>

<div role="radiogroup" aria-labelledby="part-design">
    <b id="part-design">Part design</b>
    <p>How parts look on the canvas</p>
    <div class="designs">
        {#each nodeStyles as style (style.id)}
            <label>
                <input
                    type="radio"
                    name="part-design"
                    value={style.id}
                    bind:group={settings.nodeStyle}
                />
                <PartPreview design={style.id} powered={settings.nodeStyle === style.id} />
                <span class="caption">{style.name} <small>{style.note}</small></span>
            </label>
        {/each}
    </div>
</div>

<style>
    b {
        font-weight: 500;
    }
    p {
        margin-top: 4px;
        font-size: 12px;
        color: var(--faint);
    }
    input {
        position: absolute;
        opacity: 0;
        pointer-events: none;
    }
    label {
        position: relative;
        cursor: pointer;
    }
    .theme {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 24px;
        margin-bottom: 20px;
        padding-bottom: 20px;
        border-bottom: 1px solid var(--line);
    }
    .segments {
        display: flex;
        gap: 2px;
        padding: 2px;
        background: var(--input);
        border: 1px solid var(--line);
        border-radius: var(--radius);
    }
    .segments label {
        padding: 0 16px;
        border-radius: 6px;
        line-height: 28px;
        color: var(--dim);
        transition:
            background-color 120ms var(--ease),
            color 120ms var(--ease);
    }
    .segments label:hover {
        color: var(--text);
    }
    .segments label:has(:checked) {
        background: var(--panel-2);
        color: var(--text);
    }
    label:has(:focus-visible) {
        outline: 2px solid var(--accent);
        outline-offset: 2px;
    }
    .designs {
        display: grid;
        grid-template-columns: 1fr 1fr;
        gap: 12px;
        margin-top: 12px;
    }
    .designs label {
        border-radius: 12px;
    }
    .designs label > :global(.canvas) {
        border: 1px solid var(--line);
        border-radius: 12px;
        transition: border-color 120ms var(--ease);
    }
    .designs label:hover > :global(.canvas) {
        border-color: var(--line-2);
    }
    .designs label:has(:checked) > :global(.canvas) {
        border-color: var(--selected);
    }
    .caption {
        display: flex;
        justify-content: space-between;
        padding: 4px 4px 0;
        color: var(--dim);
    }
    .designs label:has(:checked) .caption {
        color: var(--text);
    }
    small {
        font-size: 12px;
        color: var(--faint);
    }
</style>
