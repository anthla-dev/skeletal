import { expect } from '@playwright/test';
import { openProblem, test } from './support.js';

const CODE = `#include <bits/stdc++.h>
using namespace std;
int twice(int x) { return 2 * x; }
int main() {
    vector<int> v;
    cout << twice(1) << '\\n';
}
`;

test('clangd completes members, explains symbols and shows parameter hints once turned on', async ({ page }) => {
  test.setTimeout(240_000);
  await openProblem(page, { source: CODE, tests: [{ input: '', expected: '2' }] });
  await page.getByRole('button', { name: 'Settings' }).click();
  await page.getByLabel('Autocomplete suggestions while typing').check();
  await page.getByLabel(/Code intelligence with clangd/).check();
  const note = page.getByRole('dialog', { name: 'Settings' }).getByRole('status');
  await expect(note).toContainText('clangd is starting');
  await expect(note).toHaveText('clangd is ready.', { timeout: 180_000 });
  await page.keyboard.press('Escape');

  await page.locator('.monaco-editor .view-line').nth(4).click();
  await page.keyboard.press('End');
  await page.keyboard.type(' v.push');
  await expect(page.locator('.suggest-widget .monaco-list-row').filter({ hasText: 'push_back' }).first()).toBeVisible({ timeout: 30_000 });
  await page.keyboard.press('Escape');

  await page.locator('.monaco-editor .view-line').nth(5).click();
  await page.keyboard.press('End');
  await page.keyboard.type(' twice(');
  await expect(page.locator('.parameter-hints-widget')).toContainText('int x', { timeout: 30_000 });
  await page.keyboard.press('Escape');

  const call = page.locator('.monaco-editor .view-line').nth(2).getByText('twice');
  await call.hover();
  await expect(page.locator('.monaco-hover').filter({ hasText: 'int twice(int x)' }).first()).toBeVisible({ timeout: 30_000 });
});

test('Settings says why clangd stopped, and turning it off and on starts it again', async ({ page }) => {
  await page.route('**/clangd/**', (route) => route.abort());
  await openProblem(page, { source: CODE, tests: [{ input: '' }] });
  await page.getByRole('button', { name: 'Settings' }).click();
  const clangd = page.getByLabel(/Code intelligence with clangd/);
  const note = page.getByRole('dialog', { name: 'Settings' }).getByRole('status');
  await clangd.check();
  await expect(note).toHaveText('clangd stopped. Turn it off and on again to restart it. What went wrong: couldn’t download the compiler. Check your connection, then try again.');
  await page.unroute('**/clangd/**');
  await clangd.uncheck();
  await expect(note).toHaveCount(0);
  await clangd.check();
  await expect(note).toContainText('clangd is starting');
});
