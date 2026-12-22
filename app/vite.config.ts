import { svelte } from '@sveltejs/vite-plugin-svelte';
import { defineConfig } from 'vite';

// `--mode web` builds the version that runs in a browser.
export default defineConfig(({ mode }) => {
    const web = mode === 'web';
    return {
        plugins: [svelte()],
        resolve: {
            alias: { $platform: `/src/platform/${web ? 'web' : 'desktop'}.ts` },
        },
        base: web ? './' : '/',
        build: { outDir: web ? 'dist-web' : 'dist' },
        // Tauri expects a fixed port and reads the terminal output itself.
        clearScreen: false,
        server: {
            port: 5173,
            strictPort: true,
            watch: { ignored: ['**/src-tauri/**'] },
        },
    };
});
