import { readFileSync } from 'node:fs';
import { expect } from '@playwright/test';
import { openProblem, runAll, test, verdicts } from './support.js';

const ISOLATION = ['cross-origin-opener-policy', 'cross-origin-embedder-policy'];

const SOURCE = `#include <iostream>
#include <unistd.h>
int down(int n) { return n ? (down(n - 1) ^ n) + 1 : 0; }
int main() {
    int n;
    std::cin >> n;
    usleep(1000);
    std::cout << (down(n) != 0);
}`;

const DEEP = '100000';
const SHALLOW = '5';

test.beforeEach(async ({ page }) => {
  await page.route('**/*', async (route) => {
    const response = await route.fetch();
    const headers = Object.entries(response.headers()).filter(([name]) => !ISOLATION.includes(name));
    await route.fulfill({ response, headers: Object.fromEntries(headers) });
  });
});

test.afterEach(({ page }) => page.unrouteAll({ behavior: 'ignoreErrors' }));

test('a browser without shared memory, such as the one inside many Android apps, still runs programs', async ({ page }) => {
  const [isIsolated, switchesStacks] = await page.goto('/').then(() => page.evaluate(() => [crossOriginIsolated, 'promising' in WebAssembly]));
  expect(isIsolated).toBe(false);
  const input = switchesStacks ? DEEP : SHALLOW;
  await openProblem(page, { source: SOURCE, tests: [{ input, expected: '1' }, { input: '0', expected: '1' }] });
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted', 'Wrong answer']);
});

test('an interactive problem says that it needs what this browser lacks', async ({ page }) => {
  const files = { 'interactor.cpp': readFileSync('cpp/examples/interactor.cpp', 'utf8') };
  await openProblem(page, { source: 'int main() {}', checker: 'interactive', files, tests: [{ input: '42' }] });
  await runAll(page);
  await expect(page.getByText('an interactive problem needs shared memory, which this browser lacks')).toBeVisible();
});
