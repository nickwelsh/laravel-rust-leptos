import { defineConfig } from '@playwright/test';

const baseURL = 'http://127.0.0.1:8126';

export default defineConfig({
    testDir: 'tests/browser',
    outputDir: 'target/playwright',
    use: { baseURL },
    webServer: {
        command: 'cargo run -- migrate && cargo run -- serve --host 127.0.0.1 --port 8126',
        url: baseURL + '/up',
        env: {
            APP_URL: baseURL,
            DATABASE_URL: process.env.BROWSER_DATABASE_URL ?? 'postgres://postgres@127.0.0.1/folio_browser_test',
            SESSION_DRIVER: 'memory',
            CACHE_STORE: 'memory',
        },
    },
});
