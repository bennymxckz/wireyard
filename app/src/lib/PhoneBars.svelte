<script lang="ts">
    import Icon from './Icon.svelte';
    import { circuitDocument } from './document.svelte';
    import { editor } from './editor.svelte';
    import { examples } from './examples.svelte';
    import { guide } from './guide.svelte';
    import { sim } from './sim.svelte';
    import { tour } from './tour.svelte';
</script>

<header>
    <Icon name="logo" size={20} />
    <h1>{editor.nodes.length ? circuitDocument.title : 'Wireyard'}</h1>
    <button data-tour="examples" onclick={() => examples.start()}>Examples</button>
    <button aria-label="Walkthrough" onclick={() => tour.start()}>
        <Icon name="help" size={20} />
    </button>
</header>

<footer>
    <button
        class="play"
        aria-label={sim.playing ? 'Pause' : 'Play'}
        onclick={() => (sim.playing = !sim.playing)}
    >
        <Icon name={sim.playing ? 'pause' : 'play'} />
    </button>
    <button
        class="guide"
        data-tour="build-guide"
        disabled={!editor.nodes.length}
        onclick={() => guide.start()}
    >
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
        gap: 0;
        grid-area: top;
        min-width: 0;
        border-bottom: 1px solid var(--line);
    }
    h1 {
        margin: 0 auto 0 12px;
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
    header button {
        flex: none;
        height: 44px;
        min-width: 44px;
        padding: 0 12px;
        border: 0;
        color: var(--dim);
    }
    header button:last-child {
        margin-right: -12px;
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
