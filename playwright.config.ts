import { defineConfig, devices } from '@playwright/test';

const launchOptions = process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: 'chromium' };
const liveUrl = process.env.LIVE_URL;
const viewport = { width: 1400, height: 900 };
const chrome = { ...devices['Desktop Chrome'], viewport, launchOptions };
const linuxSafari = { userAgent: 'Mozilla/5.0 (X11; Linux x86_64) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.4 Safari/605.1.15' };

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
    { name: 'chromium', testMatch: /\.spec\.(ts|js)$/, use: chrome },
    { name: 'firefox', testMatch: /\.spec\.(ts|js)$/, use: { ...devices['Desktop Firefox'], viewport } },
    { name: 'webkit', testMatch: /\.spec\.(ts|js)$/, use: { browserName: 'webkit', viewport, ...(process.platform === 'linux' && linuxSafari) } },
    { name: 'bench', testMatch: /\.bench\.ts$/, use: chrome },
    { name: 'live', testMatch: /\.live\.ts$/, use: chrome },
  ],
});
