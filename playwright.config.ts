import { defineConfig, devices } from '@playwright/test';

const launchOptions = process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: 'chromium' };
const liveUrl = process.env.LIVE_URL;
const chrome = { ...devices['Desktop Chrome'], viewport: { width: 1400, height: 900 }, launchOptions };

export default defineConfig({
  testDir: 'e2e',
  timeout: 300_000,
  expect: { timeout: 30_000 },
  fullyParallel: false,
  workers: 1,
  retries: process.env.CI ? 1 : 0,
  reporter: process.env.CI ? [['github'], ['html', { open: 'never' }]] : 'list',
  use: { baseURL: liveUrl ?? 'http://127.0.0.1:4173', serviceWorkers: 'block', trace: 'retain-on-failure' },
  webServer: liveUrl ? undefined : {
    command: 'npm run build && npx vite preview --port 4173 --strictPort --host 127.0.0.1',
    url: 'http://127.0.0.1:4173',
    reuseExistingServer: !process.env.CI,
    timeout: 300_000,
  },
  projects: [
    { name: 'chromium', testMatch: /\.spec\.ts$/, use: chrome },
    { name: 'firefox', testMatch: /\.spec\.ts$/, use: { ...devices['Desktop Firefox'], viewport: { width: 1400, height: 900 } } },
    { name: 'bench', testMatch: /\.bench\.ts$/, use: chrome },
    { name: 'live', testMatch: /\.live\.ts$/, use: chrome },
  ],
});
