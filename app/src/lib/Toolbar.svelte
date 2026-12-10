<script lang="ts">
    import Icon from './Icon.svelte';
    import { circuitDocument } from './document.svelte';
    import { editor } from './editor.svelte';
    import { settings } from './settings.svelte';
    import { sim, speeds } from './sim.svelte';

    function cycleSpeed() {
        sim.speed = speeds[(speeds.indexOf(sim.speed) + 1) % speeds.length];
    }

    const fileShortcuts: Record<string, (shift: boolean) => unknown> = {
        ',': () => (settings.open = true),
        n: () => circuitDocument.newCircuit(),
        o: () => circuitDocument.open(),
        s: (shift) => circuitDocument.save(shift),
    };

    const editShortcuts: Record<string, (shift: boolean) => unknown> = {
        z: (shift) => (shift ? editor.redo() : editor.undo()),
        y: () => editor.redo(),
    };

    function onkeydown(event: KeyboardEvent) {
        const key = event.key.toLowerCase();
        const typing = event.target instanceof HTMLInputElement;
        // Inputs keep their own undo.
        const shortcut = fileShortcuts[key] ?? (typing ? undefined : editShortcuts[key]);
        if ((event.ctrlKey || event.metaKey) && shortcut) {
            event.preventDefault();
            shortcut(event.shiftKey);
            return;
        }
        if (typing) return;
        if (event.code === 'Space') {
            event.preventDefault();
            sim.playing = !sim.playing;
        } else if (event.key === '.' && !sim.playing) {
            sim.step();
        }
    }
</script>

<svelte:window {onkeydown} />

<header>
    <div class="brand"><Icon name="logo" size={18} /> Wireyard</div>
    <span class="file" title={circuitDocument.path ?? undefined}>
        {circuitDocument.title}
        {#if circuitDocument.dirty}<span class="dirty" title="Unsaved changes"></span>{/if}
    </span>

    <div class="transport">
        <button
            class="play"
            title={sim.playing ? 'Pause (Space)' : 'Play (Space)'}
            onclick={() => (sim.playing = !sim.playing)}
        >
            <Icon name={sim.playing ? 'pause' : 'play'} size={14} />
        </button>
        <button title="Step one tick (.)" disabled={sim.playing} onclick={() => sim.step()}>
            <Icon name="step" size={14} />
        </button>
        <button title="Run until nothing changes" onclick={() => sim.settle()}>Settle</button>
        <span class="time">
            t = {(sim.snapshot.ticks / 10).toFixed(1)} s <small>tick {sim.snapshot.ticks}</small>
        </span>
        <button class="speed" title="Simulation speed" onclick={cycleSpeed}>{sim.speed}×</button>
    </div>

    <div class="files">
        <button title="Undo (Ctrl+Z)" disabled={!editor.canUndo} onclick={() => editor.undo()}>
            <Icon name="undo" size={15} />
        </button>
        <button
            title="Redo (Ctrl+Shift+Z)"
            disabled={!editor.canRedo}
            onclick={() => editor.redo()}
        >
            <Icon name="redo" size={15} />
        </button>
        <span class="divider"></span>
        <button title="New circuit (Ctrl+N)" onclick={() => circuitDocument.newCircuit()}>
            <Icon name="file" size={15} />
        </button>
        <button title="Open (Ctrl+O)" onclick={() => circuitDocument.open()}>
            <Icon name="folder" size={15} />
        </button>
        <button title="Save (Ctrl+S)" onclick={() => circuitDocument.save()}>
            <Icon name="save" size={15} />
        </button>
        <span class="divider"></span>
        <button title="Settings (Ctrl+,)" onclick={() => (settings.open = true)}>
            <Icon name="settings" size={15} />
        </button>
    </div>
</header>

<style>
    header {
        grid-area: top;
        display: flex;
        align-items: center;
        gap: 12px;
        padding: 0 12px;
        background: var(--panel);
        border-bottom: 1px solid var(--line);
    }
    .brand {
        display: flex;
        align-items: center;
        gap: 8px;
        height: 28px;
        padding-right: 12px;
        border-right: 1px solid var(--line);
        font-weight: 600;
        letter-spacing: -0.01em;
    }
    .file {
        display: flex;
        align-items: center;
        gap: 8px;
        color: var(--dim);
    }
    .dirty {
        width: 6px;
        height: 6px;
        border-radius: 50%;
        background: var(--dim);
    }
    .files {
        display: flex;
        align-items: center;
        gap: 2px;
    }
    .divider {
        width: 1px;
        height: 18px;
        margin: 0 6px;
        background: var(--line);
    }
    .transport {
        display: flex;
        align-items: center;
        gap: 4px;
        margin: 0 auto;
        padding: 3px;
        border: 1px solid var(--line);
        border-radius: var(--radius-sm);
        background: var(--input);
    }
    button {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        min-width: 28px;
        height: 28px;
        padding: 0 8px;
        border: 0;
        border-radius: 4px;
        background: none;
        color: var(--dim);
        cursor: pointer;
    }
    button:hover:not(:disabled) {
        background: var(--panel-2);
        color: var(--text);
    }
    button:disabled {
        opacity: 0.4;
        cursor: default;
    }
    .play {
        background: var(--accent);
        color: var(--accent-text);
    }
    .play:hover:not(:disabled) {
        background: var(--power);
        color: var(--accent-text);
    }
    .time {
        display: flex;
        align-items: center;
        gap: 6px;
        min-width: 150px;
        height: 22px;
        padding: 0 10px;
        border-left: 1px solid var(--line);
        border-right: 1px solid var(--line);
        font: 12px var(--font-num);
    }
    .time small {
        font-size: 11px;
        color: var(--faint);
    }
    .speed {
        min-width: 40px;
        font: 12px var(--font-num);
    }
</style>
