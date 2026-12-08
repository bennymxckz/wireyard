import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

// Tauri expects a fixed port and reads the terminal output itself.
export default defineConfig({
    plugins: [svelte()],
    clearScreen: false,
    server: {
        port: 5173,
        strictPort: true,
        watch: { ignored: ['**/src-tauri/**'] },
    },
});
