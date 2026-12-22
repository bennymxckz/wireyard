<script lang="ts">
    import Switch from './Switch.svelte';
    import { settings } from './settings.svelte';
    import { updates } from './updates.svelte';
</script>

<div class="row">
    <div>
        <b id="check-updates">Check for new versions</b>
        <p>Asks GitHub once a day. You choose when to download.</p>
    </div>
    <Switch
        labelledby="check-updates"
        checked={settings.checkUpdates}
        onclick={() => {
            settings.checkUpdates = !settings.checkUpdates;
            updates.check();
        }}
    />
</div>

<div class="row">
    <div>
        <b>Wireyard {updates.current}</b>
        {#if updates.available}<p>{updates.available} is out</p>{/if}
    </div>
    {#if updates.available}
        <button onclick={() => updates.download()}>Open download page</button>
    {/if}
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
    .row {
        display: flex;
        align-items: center;
        justify-content: space-between;
        gap: 24px;
    }
    .row + .row {
        margin-top: 20px;
        padding-top: 20px;
        border-top: 1px solid var(--line);
    }
    button {
        flex: none;
        height: 32px;
        padding: 0 12px;
        border: 1px solid var(--line-2);
        border-radius: 6px;
        background: none;
        cursor: pointer;
        transition: background-color 120ms var(--ease);
    }
    button:hover {
        background: var(--panel-2);
    }
</style>
