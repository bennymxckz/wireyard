<script lang="ts">
    let { ruleset }: { ruleset?: string } = $props();
</script>

<footer>
    <span>0 parts · 0 wires</span>
    {#if ruleset}<span class="ruleset">{ruleset}</span>{/if}
</footer>

<style>
    footer {
        grid-area: status;
        display: flex;
        align-items: center;
        gap: 18px;
        padding: 0 12px;
        background: var(--panel);
        border-top: 1px solid var(--line);
        color: var(--dim);
        font-size: 12px;
    }
    .ruleset {
        margin-left: auto;
        font-family: var(--font-num);
        font-size: 11.5px;
    }
</style>
