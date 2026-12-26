import type { OutgoingHttpHeaders, ServerResponse } from 'node:http';
import { defineConfig } from 'vitest/config';
import type { Plugin } from 'vite';
import react from '@vitejs/plugin-react';
import { playwright } from '@vitest/browser-playwright';
import { existsSync, readFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { bitsetHeader } from './scripts/bitset';
import { offlineSite } from './scripts/offline';
import { preloadEngine } from './scripts/preload';
import { siteHeaders } from './scripts/site-headers';
import { zstdDecoder } from './scripts/zstd';

const clangVersion = JSON.parse(readFileSync('node_modules/@yowasp/clang/package.json', 'utf8')).version;
const inNode = { environment: 'node' as const, setupFiles: ['scripts/start-engine.ts'] };
const inChromium = {
  setupFiles: ['scripts/start-engine.browser.ts'],
  testTimeout: 180_000,
  fileParallelism: false,
  browser: {
    enabled: true,
    headless: true,
    provider: playwright({ launchOptions: process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: 'chromium' } }),
    instances: [{ browser: 'chromium' as const }],
  },
};
const clangdVersion = JSON.parse(readFileSync('node_modules/@decompme/clangd-wasm-core/package.json', 'utf8')).version;
const manifest = <T>(name: string, missing: T): T => {
  const path = join('public', 'clang', clangVersion, name);
  return existsSync(path) ? JSON.parse(readFileSync(path, 'utf8')) : missing;
};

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

const setHeaders = (wanted: OutgoingHttpHeaders = {}) => (_request: unknown, response: ServerResponse, next: () => void) => {
  for (const [name, value] of Object.entries(wanted)) if (value !== undefined) response.setHeader(name, value);
  next();
};
const headersOnEveryAnswer: Plugin = {
  name: 'headers-on-every-answer',
  configureServer: ({ config, middlewares }) => { middlewares.use(setHeaders(config.server.headers)); },
  configurePreviewServer: ({ config, middlewares }) => { middlewares.use(setHeaders(config.preview.headers)); },
};

export default defineConfig({
  plugins: [{ ...useNpmDomPurify, enforce: 'pre' }, { ...dropUnusedMonaco, enforce: 'pre' }, react(), preloadEngine(), offlineSite(), headersOnEveryAnswer],
  optimizeDeps: { include: ['react', 'react-dom/client'], rolldownOptions: { plugins: [useNpmDomPurify, dropUnusedMonaco] } },
  define: {
    __CLANG_VERSION__: JSON.stringify(clangVersion),
    __CLANGD_VERSION__: JSON.stringify(clangdVersion),
    __PCH__: JSON.stringify(manifest('pch.json', { files: {}, runtime: '' })),
    __HEADERS__: JSON.stringify(manifest('headers.json', {})),
    __LIBRARIES__: JSON.stringify(manifest('libraries.json', { plain: {}, exceptions: {} })),
    __BITSET_H__: JSON.stringify(bitsetHeader()),
    __ZSTD__: JSON.stringify(zstdDecoder()),
  },
  worker: { format: 'es' },
  server: { port: 5173, headers: isolation },
  preview: { headers: siteHeaders() },
  build: { chunkSizeWarningLimit: 8000, rolldownOptions: { input: ['index.html', 'docs.html'] } },
  test: {
    projects: [
      {
        extends: true,
        test: { name: 'node', ...inNode, include: ['src/**/*.test.ts', 'scripts/**/*.test.ts'], exclude: ['src/**/*.browser.test.ts', 'src/**/*.compile.test.ts'] },
      },
      {
        extends: true,
        test: { name: 'compile', ...inNode, include: ['src/**/*.compile.test.ts'] },
      },
      {
        extends: true,
        test: { name: 'browser', include: ['src/**/*.browser.test.ts'], exclude: ['src/services/clangd.browser.test.ts', 'src/services/parity.browser.test.ts'], ...inChromium },
      },
      {
        extends: true,
        test: { name: 'clangd', include: ['src/services/clangd.browser.test.ts'], ...inChromium },
      },
      {
        extends: true,
        test: { name: 'parity', include: ['src/services/parity.browser.test.ts'], ...inChromium },
      },
    ],
  },
});
