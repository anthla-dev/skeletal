import { expect, type Page } from '@playwright/test';
import { openProblem, runAll, test, verdicts } from './support';

const SUM = `#include <bits/stdc++.h>
int main() { int n; std::cin >> n; int s = 0; for (int i = 0; i < n; i++) { int x; std::cin >> x; s += x; } std::cout << s << '\\n'; }
`;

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

const WRONG_SUMS = `#include <iostream>
int main() { std::cout << "11\\n5\\n12\\n"; }
`;

const outline = (page: Page) => page.locator('section.case').evaluate((card) => [card, ...card.querySelectorAll('*')].map((part) => ({
  tag: part.tagName,
  attributes: [...part.attributes].map(({ name, value }) => `${name}=${value}`).sort(),
  text: part instanceof HTMLTextAreaElement
    ? part.value
    : [...part.childNodes].flatMap((node) => node instanceof Text ? node.data : []).join('').trim().replace(/^[\d.]+ (ms|KB|MB)$/, 'measured'),
})));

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
  await page.addInitScript(() => {
    document.addEventListener('scroll', () => { document.documentElement.dataset.scrolled = `${document.documentElement.dataset.scrolled ?? ''}.`; });
  });
  await page.goto('/docs#command');
  await expect(page.getByRole('heading', { name: 'Your g++ command' })).toBeInViewport();
  expect(await page.evaluate(() => document.documentElement.dataset.scrolled), 'it should jump there, not slide').toMatch(/^\.{1,3}$/);
  await expect(currentTab(page)).toHaveText('Terminal');
  await page.evaluate(() => scrollTo(0, document.documentElement.scrollHeight));
  await expect(currentTab(page)).toHaveText('Questions');
  await page.evaluate(() => scrollTo(0, 0));
  await expect(currentTab(page)).toHaveCount(0);
});

test('the wrong answer on the page looks just like a real one', async ({ page }) => {
  await page.goto('/docs');
  const shown = await outline(page);
  await openProblem(page, { source: WRONG_SUMS, tests: [{ input: '3\n4 7\n10 5\n6 6', expected: '11\n15\n12' }] });
  await runAll(page);
  expect(await outline(page)).toEqual(shown);
});

for (const { computer, platform, modifier, tabKeys } of [
  { computer: 'a Mac', platform: 'MacIntel', modifier: '⌘', tabKeys: ['Ctrl', 'Shift', 'M'] },
  { computer: 'any other computer', platform: 'Win32', modifier: 'Ctrl', tabKeys: ['Ctrl', 'M'] },
]) {
  test(`the page names the keys of ${computer}`, async ({ page }) => {
    await page.addInitScript((value) => {
      Object.defineProperties(navigator, { platform: { value }, userAgentData: { value: undefined } });
    }, platform);
    await page.goto('/docs');
    const keysTo = (action: string) => page.getByRole('row', { name: action }).locator('kbd:visible').allTextContents();
    expect(await keysTo('Download the whole problem')).toEqual([modifier, 'Shift', 'S']);
    expect(await keysTo('Make Tab leave the editor')).toEqual(tabKeys);
  });
}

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
  expect(await page.evaluate(() => navigator.clipboard.readText())).toBe(await example(page, 'Terminal').locator('pre').textContent());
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
