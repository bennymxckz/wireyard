<script lang="ts">
    import Icon from './Icon.svelte';
</script>

<header>
    <div class="brand"><Icon name="logo" size={18} /> Wireyard</div>
    <span class="file">Untitled circuit</span>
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
</style>
