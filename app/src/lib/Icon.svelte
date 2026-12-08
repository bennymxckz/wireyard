<script lang="ts">
    import { iconSvg, type IconName } from './icons';

    let { name, size = 15 }: { name: IconName; size?: number } = $props();
</script>

<svg
    width={size}
    height={size}
    viewBox="0 0 24 24"
    fill="none"
    stroke="currentColor"
    stroke-width="1.8"
    stroke-linecap="round"
    stroke-linejoin="round"
    aria-hidden="true"
>
    {@html iconSvg(name)}
</svg>
