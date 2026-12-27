<script lang="ts">
    import Icon from './Icon.svelte';
    import { circuitDocument } from './document.svelte';
    import { editor } from './editor.svelte';
    import { examples } from './examples.svelte';
    import { guide } from './guide.svelte';
    import { settings } from './settings.svelte';
    import { findCode } from './share';
    import { sim, speeds } from './sim.svelte';
    import { tour } from './tour.svelte';

    function cycleSpeed() {
        sim.speed = speeds[(speeds.indexOf(sim.speed) + 1) % speeds.length];
    }

    let copied = $state(false);

    async function share() {
        if (!(await circuitDocument.share())) return;
        copied = true;
        setTimeout(() => (copied = false), 2000);
    }

    function onpaste(event: ClipboardEvent) {
        if (
            event.target instanceof HTMLInputElement ||
            settings.open ||
            guide.open ||
            examples.open ||
            tour.offered
        ) {
            return;
        }
        const code = findCode(event.clipboardData?.getData('text') ?? '');
        if (code) circuitDocument.openShared(code);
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

<svelte:window {onkeydown} {onpaste} />

<header>
    <div class="brand"><Icon name="logo" size={20} /> Wireyard</div>
    <span class="file" title={circuitDocument.path ?? undefined}>
        {circuitDocument.title}
        {#if circuitDocument.dirty}<span class="dirty" title="Unsaved changes"></span>{/if}
    </span>

    <div class="transport" data-tour="time">
        <button
            class="play"
            title={sim.playing ? 'Pause (Space)' : 'Play (Space)'}
            onclick={() => (sim.playing = !sim.playing)}
        >
            <Icon name={sim.playing ? 'pause' : 'play'} />
        </button>
        <button title="Step one tick (.)" disabled={sim.playing} onclick={() => sim.step()}>
            <Icon name="step" />
        </button>
        <button title="Run until nothing changes" onclick={() => sim.settle()}>Settle</button>
        <span class="time" title="Game time, at 10 ticks a second">
            {(sim.snapshot.ticks / 10).toFixed(1)} s <small>tick {sim.snapshot.ticks}</small>
        </span>
        <button class="speed" title="Simulation speed" onclick={cycleSpeed}>{sim.speed}×</button>
    </div>

    <div class="files">
        <button
            title={editor.undoLabel ? `Undo “${editor.undoLabel}” (Ctrl+Z)` : 'Undo (Ctrl+Z)'}
            data-tour="undo"
            disabled={!editor.canUndo}
            onclick={() => editor.undo()}
        >
            <Icon name="undo" />
        </button>
        <button
            title={editor.redoLabel
                ? `Redo “${editor.redoLabel}” (Ctrl+Shift+Z)`
                : 'Redo (Ctrl+Shift+Z)'}
            disabled={!editor.canRedo}
            onclick={() => editor.redo()}
        >
            <Icon name="redo" />
        </button>
        <span class="divider"></span>
        <button title="New circuit (Ctrl+N)" onclick={() => circuitDocument.newCircuit()}>
            <Icon name="file" />
        </button>
        <button title="Open (Ctrl+O)" onclick={() => circuitDocument.open()}>
            <Icon name="folder" />
        </button>
        <button title="Save (Ctrl+S)" onclick={() => circuitDocument.save()}>
            <Icon name="save" />
        </button>
        <span class="divider"></span>
        <button
            title="Circuits that come with Wireyard"
            data-tour="examples"
            onclick={() => examples.start()}
        >
            Examples
        </button>
        <button
            title="Copy a link to this circuit"
            data-tour="share"
            disabled={!editor.nodes.length}
            onclick={share}
        >
            Share
        </button>
        <button
            title="Steps for building this circuit in game"
            data-tour="build-guide"
            disabled={!editor.nodes.length}
            onclick={() => guide.start()}
        >
            Build guide
        </button>
        <button title="Walkthrough" onclick={() => tour.start()}>
            <Icon name="help" />
        </button>
        <button title="Settings (Ctrl+,)" onclick={() => (settings.open = true)}>
            <Icon name="settings" />
        </button>
    </div>
    <div class="copied" role="status">
        {#if copied}<p><Icon name="check" /> Link copied</p>{/if}
    </div>
</header>

<style>
    header {
        grid-area: top;
        display: flex;
        align-items: center;
        gap: 12px;
        padding: 0 12px 0 16px;
        background: var(--panel);
        border-bottom: 1px solid var(--line);
    }
    .brand {
        display: flex;
        align-items: center;
        gap: 8px;
        height: 24px;
        padding-right: 16px;
        border-right: 1px solid var(--line);
        font-size: 14px;
        font-weight: 500;
    }
    .file {
        display: flex;
        align-items: center;
        gap: 8px;
        max-width: 240px;
        overflow: hidden;
        white-space: nowrap;
        color: var(--dim);
    }
    .dirty {
        width: 6px;
        height: 6px;
        border-radius: 50%;
        background: var(--faint);
    }
    .files {
        display: flex;
        align-items: center;
        gap: 4px;
    }
    .divider {
        width: 1px;
        height: 16px;
        margin: 0 4px;
        background: var(--line-2);
    }
    .copied {
        position: absolute;
        top: 56px;
        right: 12px;
        z-index: 1;
    }
    .copied p {
        display: flex;
        align-items: center;
        gap: 8px;
        padding: 8px 16px 8px 12px;
        background: var(--panel);
        border: 1px solid var(--line-2);
        border-radius: var(--radius);
        box-shadow: 0 8px 24px var(--shadow);
    }
    .copied :global(svg) {
        color: var(--good);
    }
    .transport {
        display: flex;
        align-items: center;
        gap: 4px;
        margin: 0 auto;
        padding: 4px;
        border: 1px solid var(--line);
        border-radius: var(--radius);
        background: var(--input);
    }
    button {
        display: inline-flex;
        align-items: center;
        justify-content: center;
        min-width: 32px;
        height: 32px;
        padding: 0 8px;
        border: 0;
        border-radius: 6px;
        background: none;
        color: var(--dim);
        cursor: pointer;
        transition:
            background-color 120ms var(--ease),
            color 120ms var(--ease),
            transform 120ms var(--ease);
    }
    .transport button {
        min-width: 28px;
        height: 28px;
        border-radius: var(--radius-sm);
    }
    button:hover:not(:disabled) {
        background: var(--panel-2);
        color: var(--text);
    }
    button:active:not(:disabled) {
        transform: scale(0.97);
    }
    button:disabled {
        opacity: 0.4;
        cursor: default;
    }
    .transport .play {
        min-width: 36px;
        background: var(--accent);
        color: var(--accent-text);
        box-shadow: inset 0 1px 0 #ffffff40;
    }
    .transport .play:hover:not(:disabled) {
        background: var(--accent-hover);
        color: var(--accent-text);
    }
    .time {
        display: flex;
        align-items: baseline;
        gap: 8px;
        min-width: 144px;
        height: 20px;
        padding: 0 12px;
        border-left: 1px solid var(--line);
        border-right: 1px solid var(--line);
        font: 12px/20px var(--font-num);
        font-variant-numeric: tabular-nums;
    }
    .time small {
        font-size: 12px;
        color: var(--faint);
    }
    .speed {
        font: 12px var(--font-num);
    }
</style>
