import { readFileSync } from 'node:fs';
import { resolve } from 'node:path';
import react from '@vitejs/plugin-react';
import { playwright } from '@vitest/browser-playwright';
import { defineConfig } from 'vitest/config';

const made = JSON.parse(readFileSync('target/site/made.json', 'utf8'));

const SLOW_TEST_MS = 180_000;

const tests = (kind = '') => [`src/**/*${kind}.test.{ts,js}`];

const inNode = { environment: 'node', setupFiles: ['scripts/start-engine.ts'] };
const inChromium = {
  setupFiles: ['scripts/start-engine.browser.ts'],
  testTimeout: SLOW_TEST_MS,
  fileParallelism: false,
  browser: {
    enabled: true,
    headless: true,
    provider: playwright({ launchOptions: process.env.CHROME_PATH ? { executablePath: process.env.CHROME_PATH } : { channel: 'chromium' } }),
    instances: [{ browser: 'chromium' }],
  },
};

const npmDomPurify = resolve('node_modules/dompurify/dist/purify.es.mjs');
const useNpmDomPurify = {
  name: 'use-npm-dompurify',
  resolveId(source, importer) {
    return source === './dompurify/dompurify.js' && importer?.includes('monaco-editor') ? npmDomPurify : null;
  },
};

const UNUSED_MONACO = [
  'external/monaco-lsp-client/',
  'vs/languages/features/',
  'vs/languages/definitions/(?!cpp/)[^/]+/register',
  'vs/editor/browser/widget/diffEditor/diffEditor(Widget|\\.contribution)',
  'vs/editor/browser/widget/multiDiffEditor/multiDiffEditorWidget',
  'vs/editor/contrib/codeAction/browser/codeActionContributions',
  'vs/editor/contrib/codelens/browser/codelensController',
  'vs/editor/contrib/diffEditorBreadcrumbs/browser/contribution',
  'vs/editor/contrib/documentSymbols/browser/documentSymbols',
  'vs/editor/contrib/floatingMenu/browser/floatingMenu.contribution',
  'vs/editor/contrib/format/browser/formatActions',
  'vs/editor/contrib/gpu/browser/gpuActions',
  'vs/editor/contrib/inlayHints/browser/inlayHintsContribution',
  'vs/editor/contrib/inlineCompletions/browser/inlineCompletions.contribution',
  'vs/editor/contrib/linkedEditing/browser/linkedEditing',
  'vs/editor/contrib/middleScroll/browser/middleScroll.contribution',
  'vs/editor/contrib/placeholderText/browser/placeholderText.contribution',
  'vs/editor/contrib/rename/browser/rename',
  'vs/editor/contrib/semanticTokens/browser/(document|viewport)SemanticTokens',
  'vs/editor/contrib/structuralDiff/common/structuralDiff.contribution',
  'vs/editor/contrib/suggest/browser/suggestInlineCompletions',
  'vs/editor/contrib/tokenization/browser/tokenization',
  'vs/editor/standalone/browser/inspectTokens/inspectTokens',
  'vs/editor/standalone/browser/quickAccess/standaloneGotoSymbolQuickAccess',
].map((path) => new RegExp(`monaco-editor/esm/${path}${path.endsWith('/') ? '' : '\\.js$'}`));
const dropUnusedMonaco = {
  name: 'drop-unused-monaco',
  load: (id) => {
    const path = id.replace(/\\/g, '/');
    return UNUSED_MONACO.some((unused) => unused.test(path)) ? 'export class DiffEditorWidget {}\nexport class MultiDiffEditorWidget {}' : null;
  },
};

const isolation = { 'Cross-Origin-Opener-Policy': 'same-origin', 'Cross-Origin-Embedder-Policy': 'require-corp' };

const setHeaders = (wanted) => (_request, response, next) => {
  for (const [name, value] of Object.entries(wanted)) response.setHeader(name, value);
  next();
};
const headersOnEveryAnswer = {
  name: 'headers-on-every-answer',
  configureServer: ({ config, middlewares }) => { middlewares.use(setHeaders(config.server.headers)); },
  configurePreviewServer: ({ config, middlewares }) => { middlewares.use(setHeaders(config.preview.headers)); },
};

export default defineConfig({
  appType: 'mpa',
  plugins: [{ ...useNpmDomPurify, enforce: 'pre' }, { ...dropUnusedMonaco, enforce: 'pre' }, react(), headersOnEveryAnswer],
  optimizeDeps: { include: ['react', 'react-dom/client'], rolldownOptions: { plugins: [useNpmDomPurify, dropUnusedMonaco] } },
  define: Object.fromEntries(Object.entries(made.define).map(([name, value]) => [name, JSON.stringify(value)])),
  worker: { format: 'es' },
  server: { port: 5173, headers: isolation },
  preview: { headers: made.headers },
  build: { chunkSizeWarningLimit: 8000, rolldownOptions: { input: ['index.html', 'docs.html'] } },
  test: {
    projects: [
      {
        extends: true,
        test: { name: 'node', ...inNode, include: [...tests(), 'scripts/**/*.test.ts'], exclude: [...tests('.browser'), ...tests('.compile')] },
      },
      {
        extends: true,
        test: { name: 'compile', ...inNode, include: tests('.compile'), testTimeout: SLOW_TEST_MS, hookTimeout: SLOW_TEST_MS },
      },
      {
        extends: true,
        test: { name: 'browser', include: tests('.browser'), exclude: ['src/services/clangd.browser.test.js', 'src/services/parity.browser.test.js'], ...inChromium },
      },
      {
        extends: true,
        test: { name: 'clangd', include: ['src/services/clangd.browser.test.js'], ...inChromium },
      },
      {
        extends: true,
        test: { name: 'parity', include: ['src/services/parity.browser.test.js'], ...inChromium },
      },
    ],
  },
});
