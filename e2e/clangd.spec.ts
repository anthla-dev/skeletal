import { expect, test } from '@playwright/test';
import { openProblem } from './support';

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
  await openProblem(page, { source: CODE, tests: [{ id: 'a', input: '', expected: '2' }] });
  await page.getByRole('button', { name: 'Settings' }).click();
  await page.getByLabel(/Code intelligence with clangd/).check();
  await page.keyboard.press('Escape');
  await expect(page.locator('.status-bar [title="clangd is ready"]')).toBeVisible({ timeout: 180_000 });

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
