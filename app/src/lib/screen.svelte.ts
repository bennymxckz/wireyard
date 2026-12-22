import { MediaQuery } from 'svelte/reactivity';

/** A screen too small for editing. The desktop app's window doesn't go this small. */
export const phone = new MediaQuery('(max-width: 720px), (max-height: 480px)');
