import { defineConfig, devices } from '@playwright/test';

const url = 'http://localhost:4173';

// Tests the browser version, which has to be built first.
export default defineConfig({
    testDir: 'tests',
    fullyParallel: true,
    forbidOnly: !!process.env.CI,
    reporter: process.env.CI ? [['github'], ['list']] : 'list',
    use: { baseURL: url, trace: 'retain-on-failure' },
    projects: [
        {
            name: 'chrome',
            testMatch: ['editor.spec.ts', 'tour.spec.ts'],
            use: { ...devices['Desktop Chrome'], permissions: ['clipboard-write'] },
        },
        {
            name: 'firefox',
            testMatch: ['editor.spec.ts', 'tour.spec.ts'],
            use: devices['Desktop Firefox'],
        },
        {
            name: 'safari',
            testMatch: ['editor.spec.ts', 'tour.spec.ts'],
            use: devices['Desktop Safari'],
        },
        { name: 'android', testMatch: 'phone.spec.ts', use: devices['Pixel 7'] },
        { name: 'iphone', testMatch: 'phone.spec.ts', use: devices['iPhone 15'] },
    ],
    webServer: {
        command: 'npx vite preview --mode web --outDir dist-web --port 4173 --strictPort',
        url,
        reuseExistingServer: !process.env.CI,
    },
});
