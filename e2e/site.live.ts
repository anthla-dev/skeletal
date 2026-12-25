import { readFileSync, readdirSync } from 'node:fs';
import { expect } from '@playwright/test';
import { siteHeaders } from '../scripts/site-headers';
import { openEditor, openProblem, runAll, test, verdicts } from './support';

const PROPAGATION_MS = 240_000;

const assetsOf = (html: string) => (html.match(/\/assets\/[\w.-]+/g) ?? []).sort();
const [version = ''] = readdirSync('dist/clang');

test.describe.configure({ mode: 'serial' });
test.use({ serviceWorkers: 'allow' });

test('the site serves the build that was just uploaded', async ({ request }) => {
  for (const page of ['index', 'docs']) {
    const built = assetsOf(readFileSync(`dist/${page}.html`, 'utf8'));
    expect(built.length).toBeGreaterThan(0);
    const path = page === 'index' ? '/' : '/docs';
    await expect.poll(async () => assetsOf(await (await request.get(path)).text()), { timeout: PROPAGATION_MS, intervals: [2000, 5000] }).toEqual(built);
  }
});

test('every security header arrives', async ({ request }) => {
  const wanted = Object.fromEntries(Object.entries(siteHeaders()).map(([name, value]) => [name.toLowerCase(), value]));
  expect(Object.keys(wanted)).toContain('cross-origin-embedder-policy');
  for (const path of ['/', '/docs']) expect((await request.get(path)).headers()).toMatchObject(wanted);
});

test('compiler files are kept for good, and a missing one is an error instead of a page', async ({ request }) => {
  const file = await request.head(`/clang/${version}/llvm.core2.wasm.bin`);
  expect(file.status()).toBe(200);
  expect(file.headers()['cache-control']).toContain('immutable');
  expect((await request.get(`/clang/${version}/missing.wasm.bin`)).status()).toBe(404);
});

const SUM = '#include <bits/stdc++.h>\nint main() { long long a, b; std::cin >> a >> b; std::cout << a + b << "\\n"; }\n';
const THROWS = '#include <bits/stdc++.h>\nint main() { std::string a; std::cin >> a; try { std::cout << std::stoi(a); } catch (const std::exception&) { std::cout << 3000000004; } }\n';

for (const [what, source] of [['a program', SUM], ['a program with exceptions', THROWS]] as const) {
  test(`${what} compiles, runs and is accepted`, async ({ page }) => {
    await openProblem(page, { source, tests: [{ input: '3000000000 4', expected: '3000000004' }] });
    await runAll(page);
    expect(await verdicts(page)).toEqual(['Accepted']);
  });
}

test('the documentation opens', async ({ page }) => {
  await page.goto('/docs');
  await expect(page.getByRole('heading', { name: 'Skeletal documentation' })).toBeVisible();
});

test('the site opens without a connection after one visit', async ({ page, context }) => {
  await openEditor(page);
  await expect.poll(() => page.evaluate(() => navigator.serviceWorker.controller?.state)).toBe('activated');
  await context.setOffline(true);
  const later = await context.newPage();
  await openEditor(later);
  expect(await later.evaluate(() => fetch('/missing').then(() => 'online', () => 'offline'))).toBe('offline');
});
