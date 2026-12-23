import { defineConfig } from 'vitest/config';
import react from '@vitejs/plugin-react';
import { playwright } from '@vitest/browser-playwright';
import { existsSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const clangVersion = JSON.parse(readFileSync('node_modules/@yowasp/clang/package.json', 'utf8')).version;
const clangdVersion = JSON.parse(readFileSync('node_modules/@decompme/clangd-wasm-core/package.json', 'utf8')).version;
const pchManifest = join('public', 'clang', clangVersion, 'pch.json');
const pch = existsSync(pchManifest) ? JSON.parse(readFileSync(pchManifest, 'utf8')) : { files: {}, names: [], runtime: '' };

const npmDomPurify = resolve('node_modules/dompurify/dist/purify.es.mjs');
const useNpmDomPurify = {
  name: 'use-npm-dompurify',
  resolveId(source: string, importer?: string) {
    return source === './dompurify/dompurify.js' && importer?.includes('monaco-editor') ? npmDomPurify : null;
  },
};

const UNUSED_MONACO = /monaco-editor\/esm\/(?:external\/monaco-lsp-client\/|vs\/languages\/features\/|vs\/languages\/definitions\/(?!cpp\/)[^/]+\/register\.js)/;
const dropUnusedMonaco = {
  name: 'drop-unused-monaco',
  load: (id: string) => (UNUSED_MONACO.test(id.replace(/\\/g, '/')) ? 'export {};' : null),
};

const isolation = { 'Cross-Origin-Opener-Policy': 'same-origin', 'Cross-Origin-Embedder-Policy': 'require-corp' };

const security = Object.fromEntries(
  readFileSync('public/_headers', 'utf8')
    .split('\n/clang/*')[0]!
    .split('\n')
    .map((line) => /^\s+([\w-]+):\s*(.+)$/.exec(line))
    .filter((m): m is RegExpExecArray => m !== null)
    .map((m) => [m[1], m[2]]),
);

export default defineConfig({
  plugins: [{ ...useNpmDomPurify, enforce: 'pre' }, { ...dropUnusedMonaco, enforce: 'pre' }, react()],
  optimizeDeps: { rolldownOptions: { plugins: [useNpmDomPurify, dropUnusedMonaco] } },
  define: { __PROBE_SETTLE__: JSON.stringify(Number(process.env.PROBE_SETTLE || 150)), __CLANG_VERSION__: JSON.stringify(clangVersion), __CLANGD_VERSION__: JSON.stringify(clangdVersion), __PCH__: JSON.stringify(pch) },
  worker: { format: 'es' },
  server: { port: 5173, headers: isolation },
  preview: { headers: security },
  build: { chunkSizeWarningLimit: 8000 },
  test: {
    projects: [
      {
        extends: true,
        test: { name: 'node', environment: 'node', include: ['src/**/*.test.ts', 'scripts/**/*.test.ts'], exclude: ['src/**/*.browser.test.ts'] },
      },
      {
        extends: true,
        test: {
          name: 'browser',
          include: ['src/**/*.browser.test.ts'],
          exclude: ['src/services/clangd.browser.test.ts'],
          testTimeout: 180_000,
          fileParallelism: false,
          browser: {
            enabled: true,
            headless: true,
            provider: playwright({ launchOptions: { executablePath: process.env.CHROME_PATH || undefined, channel: process.env.PROBE_CHANNEL || undefined } }),
            instances: [{ browser: 'chromium' }],
          },
        },
      },
      {
        extends: true,
        test: {
          name: 'clangd',
          include: ['src/services/clangd.browser.test.ts'],
          testTimeout: 180_000,
          fileParallelism: false,
          browser: {
            enabled: true,
            headless: true,
            provider: playwright({ launchOptions: { executablePath: process.env.CHROME_PATH || undefined, channel: process.env.PROBE_CHANNEL || undefined } }),
            instances: [{ browser: 'chromium' }],
          },
        },
      },
    ],
  },
});
