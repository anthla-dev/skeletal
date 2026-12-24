import { expect, type Page } from '@playwright/test';
import { compileCommand, defaultPrefs } from '../src/core/prefs';
import { openProblem, runAll, test, verdicts } from './support';

const SUM = `#include <bits/stdc++.h>
int main() { int n; std::cin >> n; int s = 0; for (int i = 0; i < n; i++) { int x; std::cin >> x; s += x; } std::cout << s << '\\n'; }
`;

const IGNORES_SEVENS = SUM.replace('s += x', 's += x == 7 ? 0 : x');

const GUESSER = `#include <bits/stdc++.h>
using namespace std;
int main() {
    int lo = 1, hi = 1000000;
    string reply;
    while (reply != "found") {
        int guess = (lo + hi) / 2;
        cout << guess << endl;
        cin >> reply;
        if (reply == "higher") lo = guess + 1; else hi = guess - 1;
    }
}
`;

const tabs = (page: Page) => page.getByRole('navigation', { name: 'Sections' });
const currentTab = (page: Page) => tabs(page).locator('[aria-current]');
const example = (page: Page, name: string) => page.getByRole('figure', { name });

async function exampleCode(page: Page, name: string) {
  await page.goto('/docs');
  return (await example(page, name).locator('pre').textContent()) ?? '';
}

test('Docs opens a tab of its own, which closes on the way back to the editor', async ({ page, context }) => {
  await openProblem(page, { source: SUM, tests: [{ input: '1\n5', expected: '5' }] });
  const [docs] = await Promise.all([context.waitForEvent('page'), page.getByRole('link', { name: 'Docs' }).click()]);
  await expect(docs.getByRole('heading', { level: 1 })).toHaveText('Skeletal documentation');
  await tabs(docs).getByRole('link', { name: 'Terminal' }).click();
  await expect(docs.getByRole('heading', { name: 'The terminal', exact: true })).toBeInViewport();
  const closed = docs.waitForEvent('close');
  await docs.getByRole('link', { name: 'Open the editor' }).click().catch(() => undefined);
  await closed;
  await expect(page.locator('.editor .view-lines')).toHaveText(/main/);
});

test('once the editor is closed, its docs tab can become the editor', async ({ page, context }) => {
  const openDocs = async (editor: Page) => {
    const [docs] = await Promise.all([context.waitForEvent('page'), editor.getByRole('link', { name: 'Docs' }).click()]);
    await expect(docs.getByRole('heading', { level: 1 })).toHaveText('Skeletal documentation');
    return docs;
  };
  await page.goto('/');
  const tab = await openDocs(page);
  await page.close();
  await tab.getByRole('link', { name: 'Open the editor' }).click();
  await expect(tab.locator('.monaco-editor').first()).toBeVisible({ timeout: 60_000 });
  await openDocs(tab);
  await expect(tab.locator('.monaco-editor').first()).toBeVisible();
});

test('a link to a topic lands on it, and the tabs follow the reader', async ({ page }) => {
  await page.goto('/docs#command');
  await expect(page.getByRole('heading', { name: 'Your g++ command' })).toBeInViewport();
  await expect(currentTab(page)).toHaveText('Terminal');
  await page.evaluate(() => scrollTo(0, document.documentElement.scrollHeight));
  await expect(currentTab(page)).toHaveText('Questions');
  await page.evaluate(() => scrollTo(0, 0));
  await expect(currentTab(page)).toHaveCount(0);
});

test('nothing on the page is wider than a phone', async ({ page }) => {
  await page.setViewportSize({ width: 360, height: 780 });
  await page.goto('/docs');
  await expect(page.getByRole('heading', { level: 1 })).toBeVisible();
  expect(await page.evaluate(() => document.documentElement.scrollWidth - innerWidth)).toBeLessThanOrEqual(0);
});

test('Copy puts the g++ command on the clipboard', async ({ page, context, browserName }) => {
  test.skip(browserName !== 'chromium', 'Only Chromium lets a test read the clipboard.');
  await context.grantPermissions(['clipboard-read', 'clipboard-write']);
  await page.goto('/docs');
  await example(page, 'Terminal').getByRole('button', { name: 'Copy' }).click();
  await expect(example(page, 'Terminal').getByRole('button', { name: 'Copied' })).toBeVisible();
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(compileCommand(defaultPrefs(14)));
});

test('the generator on the page makes a new input each round, until one breaks main.cpp', async ({ page }) => {
  const files = { 'gen.cpp': await exampleCode(page, 'gen.cpp'), 'brute.cpp': SUM };
  await openProblem(page, { source: IGNORES_SEVENS, tests: [{ input: '1\n5', expected: '5' }], files });
  await page.getByRole('button', { name: 'Stress test' }).click();
  await expect(page.getByRole('status').filter({ hasText: /^Stress run [2-9]: Wrong answer/ })).toBeVisible({ timeout: 240_000 });
});

test('the interactor on the page accepts a binary search and explains why it rejects a slow one', async ({ page }) => {
  const files = { 'interactor.cpp': await exampleCode(page, 'interactor.cpp') };
  const tests = [{ input: '777' }];
  await openProblem(page, { source: GUESSER, checker: 'interactive', tests, files });
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted']);
  await openProblem(page, { source: GUESSER.replace('(lo + hi) / 2', 'lo'), checker: 'interactive', tests, files });
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Wrong answer']);
  await expect(page.getByRole('region', { name: 'Case 1' })).toContainText('The number was not found in 20 guesses.');
});

test('the checker on the page accepts any pair with the right sum, and no other', async ({ page }) => {
  const files = { 'checker.cpp': await exampleCode(page, 'checker.cpp') };
  const source = '#include <bits/stdc++.h>\nint main() { int n; std::cin >> n; std::cout << 1 << " " << std::min(n - 1, 8); }\n';
  await openProblem(page, { source, checker: 'custom', tests: [{ input: '9' }, { input: '10' }], files });
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted', 'Wrong answer']);
  await expect(page.getByRole('region', { name: 'Case 2' })).toContainText('1 + 8 is not 10');
});
