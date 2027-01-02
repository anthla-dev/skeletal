import { readFile } from 'node:fs/promises';
import { expect } from '@playwright/test';
import { openStart, test, turnOnPanels } from './support.js';

const firstInput = (page) => page.getByRole('region', { name: 'Case 1', exact: true }).getByRole('textbox').first();

async function hold(page, files) {
  let decide;
  const decided = new Promise((resolve) => { decide = resolve; });
  await page.route(files, async (route) => ((await decided) === 'arrives' ? route.continue() : route.abort()));
  return decide;
}

async function openWithoutEditor(page) {
  const editor = await hold(page, '**/assets/editors-*.js');
  await page.goto('/');
  await turnOnPanels(page);
  await firstInput(page).fill('3 4');
  await expect(page.locator('.monaco-editor')).toHaveCount(0);
  return editor;
}

test('the page shows before its module arrives, and looks the same once that lets people use it', async ({ page }) => {
  await hold(page, /\/(editors|terminal)-[\w-]+\.js$/);
  const module = await hold(page, '**/assets/page-*.wasm');
  await page.goto('/', { waitUntil: 'domcontentloaded' });
  const app = page.locator('.app');
  await expect(app).toBeVisible();
  await expect(app).toHaveAttribute('inert');
  expect(await page.evaluate(async () => (await document.fonts.load('16px icons')).map(({ status }) => status))).toEqual(['loaded']);
  const first = await page.screenshot();
  module('arrives');
  await expect(app).not.toHaveAttribute('inert');
  await expect.poll(async () => first.equals(await page.screenshot())).toBe(true);
});

test('the page can be used before its editor arrives, which then leaves the focus where it is', async ({ page }) => {
  const editor = await openWithoutEditor(page);
  editor('arrives');
  await expect(page.locator('.editor .view-lines')).toContainText('int main()');
  await expect(firstInput(page)).toBeFocused();
  await expect(firstInput(page)).toHaveValue('3 4');
});

test('an editor that doesn’t arrive keeps the work', async ({ page }) => {
  const editor = await openWithoutEditor(page);
  editor('fails');
  await expect(page.locator('.recovery').getByRole('alert')).toContainText('Your code, cases and files are still here');
  const clicked = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Download problem' }).click();
  expect(JSON.parse(await readFile(await (await clicked).path(), 'utf8')).tests).toMatchObject([{ input: '3 4' }]);
});

test('the page asks for its module before its script does, and only one time', async ({ page, browserName }) => {
  test.skip(browserName !== 'chromium', 'only Chrome is known to list each request once');
  await openStart(page);
  const asked = await page.evaluate(() => performance.getEntriesByType('resource').filter(({ name }) => /page-[^/]+\.wasm$/.test(name)).map(({ initiatorType }) => initiatorType));
  expect(asked).toEqual(['link']);
});
