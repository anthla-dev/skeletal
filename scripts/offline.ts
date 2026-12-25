import { createHash } from 'node:crypto';
import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { transformWithOxc, type Plugin } from 'vite';
import { TOOLS_CACHE } from '../src/core/kept-files';

const WORKER = join('src', 'workers', 'offline.sw.ts');
const PAGES = ['index.html', 'docs.html'];

export const RETIRED = `self.addEventListener('install', () => self.skipWaiting());
self.addEventListener('activate', (e) => e.waitUntil((async () => {
  for (const name of await caches.keys()) await caches.delete(name);
  await self.registration.unregister();
})()));
`;

const toolFiles = () => ['clang', 'clangd'].flatMap((folder) => readdirSync(join('public', folder)).flatMap((version) =>
  readdirSync(join('public', folder, version)).map((file) => `/${folder}/${version}/${file}`))).sort();

export function offlineSite({ retired = false } = {}): Plugin {
  return {
    name: 'offline-site',
    apply: 'build',
    enforce: 'post',
    async generateBundle(_, bundle) {
      if (retired) {
        this.emitFile({ type: 'asset', fileName: 'sw.js', source: RETIRED });
        return;
      }
      const pages = PAGES.map((name) => {
        const page = bundle[name];
        if (page?.type !== 'asset') throw new Error(`${name} is missing from the build`);
        return String(page.source);
      });
      const { code } = await transformWithOxc(readFileSync(WORKER, 'utf8'), WORKER);
      const assets = Object.keys(bundle).filter((name) => name.startsWith('assets/')).sort().map((name) => `/${name}`);
      const downloads = toolFiles();
      const site = {
        files: [...assets, ...downloads.filter((file) => /\.m?js$/.test(file))],
        tools: downloads.filter((file) => file.endsWith('.bin')).map((file) => file.slice(0, -'.bin'.length)),
        toolsCache: TOOLS_CACHE,
      };
      const headers = readFileSync(join('public', '_headers'), 'utf8');
      const version = createHash('sha256').update(JSON.stringify([site, pages, headers, code])).digest('hex').slice(0, 16);
      this.emitFile({ type: 'asset', fileName: 'sw.js', source: `const SITE = ${JSON.stringify({ version, ...site })};\n${code}` });
    },
  };
}
