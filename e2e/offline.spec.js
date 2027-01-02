import { readFileSync, readdirSync } from 'node:fs';
import { join } from 'node:path';
import { expect } from '@playwright/test';
import { SiteServer } from './site-server.js';
import { openEditor, openProblem, runAll, test, verdicts } from './support.js';

let site;

test.use({ baseURL: SiteServer.address, serviceWorkers: 'allow' });

test.beforeEach(async () => {
  site = new SiteServer();
  await site.start();
});

test.afterEach(() => site.stop());

const SUM = (note) => `#include <bits/stdc++.h>
int main() {
  long long a, b;
  std::cin >> a >> b;
  std::cout << a + b << "\\n";
  std::cerr << "${note}";
}
`;

const NEEDS_THE_REST_OF_CLANG = `#include <bits/stdc++.h>
int main() {
  long long a, b;
  std::cin >> a >> b;
  static void* places[] = {&&sum, &&end};
  goto *places[a > b];
sum:
  std::cout << a + b << "\\n";
end:;
}
`;

const NO_TAB_MS = 500;

const TOOLS = ['c++23.pch', 'clang-data.wasm', 'clang-rest.wasm', 'clang.wasm', 'commands.json', 'fast-io.o', 'libc++.a', 'libc++abi.a', 'usr.bundle'];

const caches = (page) => page.evaluate(async () => {
  const all = {};
  for (const name of await window.caches.keys()) all[name] = (await (await window.caches.open(name)).keys()).map((request) => new URL(request.url).pathname).sort();
  return all;
});

const siteCaches = async (page) => Object.keys(await caches(page)).filter((name) => name.startsWith('skeletal-site-'));

const takenOver = (page) => expect.poll(() => page.evaluate(() => navigator.serviceWorker.controller?.state ?? 'none')).toBe('activated');

async function publish(title, version) {
  site.changed.set('/index.html', (await site.file('index.html')).replace('<title>Skeletal</title>', `<title>${title}</title>`));
  site.changed.set('/sw.js', (await site.file('sw.js')).replace(/"version":"\w+"/, `"version":"${version}"`));
}

const update = (page) => page.evaluate(async () => {
  const registration = await navigator.serviceWorker.getRegistration();
  await registration?.update().catch(() => undefined);
  const next = registration?.installing;
  if (next) await new Promise((resolve) => next.addEventListener('statechange', resolve, { once: true }));
  return next?.state ?? 'none';
});

test('works without a connection after one visit, and keeps nothing of the user', async ({ page, context }) => {
  await openProblem(page, { source: SUM('my own note'), tests: [{ input: '3000000000 4', expected: '3000000004' }] });
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted']);
  await takenOver(page);
  await expect.poll(async () => (await caches(page))['skeletal-tools']?.map((path) => path.replace(/.*\/|-[0-9a-f]{16}/g, '')).sort()).toEqual(TOOLS);
  const mentions = await page.evaluate(async () => {
    const found = [];
    for (const name of await window.caches.keys()) {
      const cache = await window.caches.open(name);
      for (const request of await cache.keys()) if ((await (await cache.match(request)).text()).includes('my own note')) found.push(request.url);
    }
    return found;
  });
  expect(mentions).toEqual([]);

  await site.stop();
  const later = await context.newPage();
  await openProblem(later, { source: NEEDS_THE_REST_OF_CLANG, tests: [{ input: '1 2', expected: '3' }, { input: '1 2', expected: '4' }] });
  await runAll(later);
  expect(await verdicts(later)).toEqual(['Accepted', 'Wrong answer']);
  await later.getByRole('tab', { name: 'Terminal' }).click();
  await expect(later.locator('.xterm')).toBeVisible();
  await later.goto('/docs#privacy');
  await expect(later.getByRole('heading', { name: 'Skeletal documentation' })).toBeVisible();
});

test('says what is missing if it goes offline before the first run', async ({ page, context }) => {
  await openEditor(page);
  await takenOver(page);
  await site.stop();
  const later = await context.newPage();
  await openEditor(later);
  await runAll(later);
  await expect(later.getByText('couldn’t download the compiler. Check your connection, then try again.', { exact: true })).toBeVisible();
});

test('shows a new version at once, and drops the old files when no tab uses them', async ({ page, context }) => {
  await openEditor(page);
  await takenOver(page);
  const [old] = await siteCaches(page);
  const current = JSON.parse((await site.file('sw.js')).match(/const SITE = (.*);\n/)[1]).tools[0];
  await page.evaluate(async (file) => {
    const tools = await window.caches.open('skeletal-tools');
    for (const path of [file, '/clang/1.0.0/llvm.core.wasm']) await tools.put(path, new Response('x'));
  }, current);

  await publish('Next', 'next');
  const second = await context.newPage();
  await openEditor(second);
  await expect(second).toHaveTitle('Next');
  await expect.poll(() => page.evaluate(async () => (await navigator.serviceWorker.getRegistration())?.waiting?.state)).toBe('installed');
  expect(await siteCaches(page)).toEqual([old, 'skeletal-site-next'].sort());

  await site.stop();
  const third = await context.newPage();
  await openEditor(third);
  await expect(third).toHaveTitle('Skeletal');

  const last = await context.newPage();
  for (const tab of [page, second, third]) await tab.close();
  await expect(async () => {
    await last.goto('about:blank');
    await last.waitForTimeout(NO_TAB_MS);
    await openEditor(last);
    await expect(last).toHaveTitle('Next', { timeout: 1000 });
  }).toPass();
  await expect.poll(() => caches(last).then((all) => [Object.keys(all).sort(), all['skeletal-tools']])).toEqual([['skeletal-site-next', 'skeletal-tools'], [current]]);
});

test('runs code in a tab that was open while a deploy removed its files', async ({ page }) => {
  await openEditor(page);
  await takenOver(page);
  const files = JSON.parse((await site.file('sw.js')).match(/const SITE = (.*);\n/)[1]).files;
  for (const file of files) site.changed.set(file, null);
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Ran without a check']);
});

test('leaves out a version that is only half there', async ({ page }) => {
  await openEditor(page);
  await takenOver(page);
  const before = await siteCaches(page);
  await publish('Next', 'next');
  site.changed.set('/index.html', (await site.file('index.html')).replace(/index-[\w-]+\.js/, 'index-unknown.js'));
  expect(await update(page)).toBe('redundant');
  expect(await siteCaches(page)).toEqual(before);
});

test('opens from its own copy while the site is slow or failing', async ({ page, context }) => {
  await openEditor(page);
  await takenOver(page);
  for (const pages of ['failing', 'silent']) {
    site.pages = pages;
    const tab = await context.newPage();
    await openEditor(tab);
    await expect(tab).toHaveTitle('Skeletal');
  }
});

test('replaces kept files that are damaged', async ({ page, context }) => {
  const problem = { source: NEEDS_THE_REST_OF_CLANG, tests: [{ input: '1 2', expected: '3' }] };
  await openProblem(page, problem);
  await runAll(page);
  const sizes = () => page.evaluate(async () => {
    const tools = await window.caches.open('skeletal-tools');
    return Promise.all((await tools.keys()).map(async (request) => (await (await tools.match(request)).blob()).size));
  });
  await expect.poll(async () => (await sizes()).length).toBe(TOOLS.length);
  const whole = await sizes();
  await page.evaluate(async () => {
    const tools = await window.caches.open('skeletal-tools');
    for (const request of await tools.keys()) {
      const file = await tools.match(request);
      const half = (await file.arrayBuffer()).slice(0, 1000);
      await tools.put(request, new Response(half, { headers: file.headers }));
    }
  });
  const later = await context.newPage();
  await openProblem(later, problem);
  await runAll(later);
  expect(await verdicts(later)).toEqual(['Accepted']);
  await expect.poll(async () => (await sizes()).sort()).toEqual(whole.sort());
});

test('can be switched off for everyone', async ({ page }) => {
  await openEditor(page);
  await takenOver(page);
  site.changed.set('/sw.js', readFileSync('src/workers/retired.sw.js', 'utf8'));
  await update(page);
  await expect.poll(() => page.evaluate(async () => [(await navigator.serviceWorker.getRegistrations()).length, (await window.caches.keys()).length])).toEqual([0, 0]);
  await openEditor(page);
});

test.describe('right after a deploy', () => {
  test.use({ serviceWorkers: 'block' });

  test('a run waits for files that aren’t there yet, from the page’s module to the compiler', async ({ page }) => {
    const [clang = ''] = readdirSync('dist/clang');
    const files = { assets: ['page', 'compile.worker', 'builder', 'zstd', 'run.worker', 'runner'], [`clang/${clang}`]: ['usr', 'clang', 'fast-io'] };
    for (const [folder, names] of Object.entries(files)) {
      for (const name of names) {
        const found = readdirSync(join('dist', folder)).filter((file) => file.replace(/-[\w-]{8,16}\..*/, '') === name);
        expect(found).toHaveLength(1);
        site.missing.set(`/${folder}/${found[0]}`, 2);
      }
    }
    await openProblem(page, { source: SUM(''), tests: [{ input: '3000000000 4', expected: '3000000004' }] });
    await runAll(page);
    expect(await verdicts(page)).toEqual(['Accepted']);
    expect(new Set(site.missing.values())).toEqual(new Set([0]));
  });
});
