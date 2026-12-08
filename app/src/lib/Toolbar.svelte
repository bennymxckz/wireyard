<script lang="ts">
    import Icon from './Icon.svelte';
    import { sim, speeds } from './sim.svelte';

    function cycleSpeed() {
        sim.speed = speeds[(speeds.indexOf(sim.speed) + 1) % speeds.length];
    }

    function onkeydown(event: KeyboardEvent) {
        if (event.target instanceof HTMLInputElement) return;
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
    <span class="file">Untitled circuit</span>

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
        color: var(--dim);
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
