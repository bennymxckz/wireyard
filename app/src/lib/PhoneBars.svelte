<script lang="ts">
    import Icon from './Icon.svelte';
    import { circuitDocument } from './document.svelte';
    import { editor } from './editor.svelte';
    import { examples } from './examples.svelte';
    import { guide } from './guide.svelte';
    import { sim } from './sim.svelte';
</script>

<header>
    <Icon name="logo" size={20} />
    <h1>{editor.nodes.length ? circuitDocument.title : 'Wireyard'}</h1>
    <button class="examples" onclick={() => examples.start()}>Examples</button>
</header>

<footer>
    <button
        class="play"
        aria-label={sim.playing ? 'Pause' : 'Play'}
        onclick={() => (sim.playing = !sim.playing)}
    >
        <Icon name={sim.playing ? 'pause' : 'play'} />
    </button>
    <button class="guide" disabled={!editor.nodes.length} onclick={() => guide.start()}>
        Build guide
    </button>
</footer>

<style>
    header,
    footer {
        display: flex;
        align-items: center;
        gap: 12px;
        padding: 0 16px;
        background: var(--panel);
    }
    header {
        grid-area: top;
        min-width: 0;
        border-bottom: 1px solid var(--line);
    }
    h1 {
        overflow: hidden;
        font-size: 15px;
        font-weight: 500;
        text-overflow: ellipsis;
        white-space: nowrap;
    }
    footer {
        grid-area: status;
        border-top: 1px solid var(--line);
    }
    button {
        display: grid;
        place-items: center;
        height: 48px;
        border: 1px solid var(--line-2);
        border-radius: 12px;
        background: none;
        font-size: 15px;
        font-weight: 500;
    }
    button:disabled {
        opacity: 0.4;
    }
    .examples {
        flex: none;
        height: 44px;
        margin: 0 -12px 0 auto;
        padding: 0 12px;
        border: 0;
        color: var(--dim);
    }
    .play {
        width: 56px;
    }
    .guide {
        flex: 1;
        border-color: transparent;
        background: var(--accent);
        color: var(--accent-text);
    }
</style>
