<script lang="ts">
    import Icon from './Icon.svelte';
    import { picture, type PartInfo } from './catalog';
    import { partIcon } from './icons';

    let { part, size }: { part: PartInfo; size: number } = $props();

    let missing = $state(false);
</script>

{#if missing}
    <Icon name={partIcon(part)} size={Math.round(size * 0.6)} />
{:else}
    <img
        src={picture(part.kind)}
        alt=""
        width={size}
        height={size}
        decoding="async"
        draggable="false"
        onerror={() => (missing = true)}
    />
{/if}

<style>
    img {
        display: block;
        object-fit: contain;
    }
</style>
