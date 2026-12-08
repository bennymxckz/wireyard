<script lang="ts">
    import { onMount } from 'svelte';
    import Canvas from './lib/Canvas.svelte';
    import Inspector from './lib/Inspector.svelte';
    import PartsPanel from './lib/PartsPanel.svelte';
    import StatusBar from './lib/StatusBar.svelte';
    import Toolbar from './lib/Toolbar.svelte';
    import { loadCatalog, type CatalogInfo } from './lib/catalog';

    let catalog = $state<CatalogInfo>();
    let error = $state<string>();

    onMount(async () => {
        try {
            catalog = await loadCatalog();
        } catch (e) {
            error = String(e);
        }
    });
</script>

<div class="app">
    <Toolbar />
    <PartsPanel parts={catalog?.parts ?? []} {error} />
    <Canvas />
    <Inspector />
    <StatusBar ruleset={catalog?.ruleset} />
</div>

<style>
    .app {
        height: 100%;
        display: grid;
        grid-template-rows: 48px 1fr 30px;
        grid-template-columns: 248px 1fr 288px;
        grid-template-areas:
            'top top top'
            'parts canvas inspector'
            'status status status';
    }
</style>
