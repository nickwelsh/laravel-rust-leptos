import { randomUUID } from 'node:crypto';
import { defineConfig } from '@playwright/test';

const baseURL = 'http://localhost:8126';
export default defineConfig({
    testDir: 'tests/browser',
    outputDir: 'target/playwright',
    workers: 1,
    use: { actionTimeout: 8000, baseURL, launchOptions: { executablePath: process.env.CHROMIUM_PATH } },
    webServer: {
        command:
            'cargo run -- migrate && cargo run -- serve --host 127.0.0.1 --port 8126 >target/starter-browser-mail.log 2>&1',
        url: baseURL + '/up',
        env: {
            APP_URL: baseURL,
            DATABASE_URL: process.env.BROWSER_DATABASE_URL ?? 'postgres://postgres@127.0.0.1/starter_browser_test',
            SESSION_DRIVER: 'database',
            CACHE_STORE: 'database',
            CACHE_PREFIX: 'starter-browser-' + randomUUID(),
            QUEUE_CONNECTION: 'sync',
            MAIL_MAILER: 'log',
            LOG_CHANNEL: 'stderr',
            LOG_LEVEL: 'info',
            RUST_LOG: 'laravel::mail=info,warn',
            LOG_FORMAT: 'json',
        },
    },
});
