<script lang="ts">
    import { desktop } from '$platform';
    import { SvelteFlowProvider } from '@xyflow/svelte';
    import { onMount, untrack } from 'svelte';
    import BuildGuide from './lib/BuildGuide.svelte';
    import Canvas from './lib/Canvas.svelte';
    import Checks from './lib/Checks.svelte';
    import Gallery from './lib/Gallery.svelte';
    import Inspector from './lib/Inspector.svelte';
    import PhoneBars from './lib/PhoneBars.svelte';
    import PartsPanel from './lib/PartsPanel.svelte';
    import SettingsDialog from './lib/SettingsDialog.svelte';
    import StatusBar from './lib/StatusBar.svelte';
    import Toolbar from './lib/Toolbar.svelte';
    import TourOffer from './lib/TourOffer.svelte';
    import TourSteps from './lib/TourSteps.svelte';
    import Warnings from './lib/Warnings.svelte';
    import { loadCatalog } from './lib/catalog';
    import { openLink, watchWindow } from './lib/document.svelte';
    import { editor } from './lib/editor.svelte';
    import { live, watchLive } from './lib/live.svelte';
    import { phone } from './lib/screen.svelte';
    import { settings } from './lib/settings.svelte';
    import { sim } from './lib/sim.svelte';
    import { tour } from './lib/tour.svelte';
    import { updates } from './lib/updates.svelte';

    let error = $state<string>();

    watchWindow();
    if (desktop) watchLive();

    onMount(() => {
        if (desktop) updates.start();
    });

    onMount(async () => {
        try {
            editor.catalog = await loadCatalog();
            const linked = !desktop && openLink();
            if (!linked && !settings.tourOffered) await tour.offer();
        } catch (e) {
            error = String(e);
        }
    });

    $effect(() => {
        document.documentElement.dataset.theme = settings.colours;
    });

    // Rebuild the simulation whenever the circuit changes, and make it an undo step.
    let running = 0;
    $effect(() => {
        const circuit = JSON.parse(editor.circuitKey);
        const revision = live.revision;
        const fresh = editor.openings !== running;
        running = editor.openings;
        untrack(() => {
            sim.load(circuit, revision, fresh);
            editor.checkpoint();
        });
    });

    // One tick is 0.1 s in game.
    $effect(() => {
        if (!sim.playing) return;
        const ticks = sim.speed;
        const timer = setInterval(() => sim.step(ticks), 100);
        return () => clearInterval(timer);
    });

    // The webview reloads the page on F5 or Ctrl+R, which would lose the circuit.
    function onkeydown(event: KeyboardEvent) {
        if (!desktop) return;
        const ctrl = event.ctrlKey || event.metaKey;
        if (event.key === 'F5' || (ctrl && event.key.toLowerCase() === 'r')) event.preventDefault();
    }
</script>

<!-- The webview's own menu (Back, Reload, Inspect) makes no sense in the app. -->
<svelte:window
    oncontextmenu={(e) => {
        if (desktop && !(e.target instanceof HTMLInputElement)) e.preventDefault();
    }}
    {onkeydown}
    onhashchange={openLink}
/>

<SvelteFlowProvider>
    <div class={['app', phone.current && 'phone', tour.step && !tour.step.marks && 'explaining']}>
        {#if phone.current}
            <PhoneBars />
        {:else}
            <Toolbar />
            <PartsPanel parts={editor.catalog?.parts ?? []} {error} />
        {/if}
        <Canvas />
        {#if !phone.current}
            <div class="side">
                <Inspector />
                <Checks />
                <Warnings />
            </div>
            <StatusBar />
        {/if}
    </div>
    <Gallery />
    <BuildGuide />
    <SettingsDialog />
    <TourOffer />
    {#if tour.step}<TourSteps step={tour.step} />{/if}
</SvelteFlowProvider>

<style>
    .app {
        height: 100%;
        display: grid;
        grid-template-rows: 48px 1fr 30px;
        grid-template-columns: 248px 1fr 288px;
        grid-template-areas:
            'top top top'
            'parts canvas side'
            'status status status';
    }
    .app.phone {
        grid-template-rows: 48px 1fr 72px;
        grid-template-columns: 1fr;
        grid-template-areas:
            'top'
            'canvas'
            'status';
    }
    /* A phone on its side has no room under the circuit for the walkthrough. */
    @media (orientation: landscape) {
        .app.phone.explaining {
            grid-template-columns: 336px 1fr;
            grid-template-areas:
                'top top'
                '. canvas'
                'status status';
        }
    }
    .side {
        grid-area: side;
        display: flex;
        flex-direction: column;
        min-height: 0;
    }
</style>
