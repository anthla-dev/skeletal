import { expect, type Page } from '@playwright/test';
import { openProblem, test } from './support';

const CODE = `#include <bits/stdc++.h>
using namespace std;
int main() {
    int total = 0;
    cout << total << '\\n';
}
`;

const errors = (page: Page) => page.locator('.monaco-editor .squiggly-error');

async function typeAt(page: Page, line: number, text: string) {
  await page.locator('.monaco-editor .view-line').nth(line - 1).click();
  await page.keyboard.press('End');
  await page.keyboard.type(text);
}

test('underlines a mistake as you type, without pressing Run, and clears it once fixed', async ({ page }) => {
  await openProblem(page, { source: CODE, tests: [{ id: 'a', input: '', expected: '0' }] });
  await typeAt(page, 4, ' = ;');
  await expect(errors(page).first()).toBeVisible({ timeout: 120_000 });
  await expect(page.getByRole('button', { name: /^[1-9]\d* errors, 0 warnings/ })).toBeVisible();
  await expect(page.getByRole('region', { name: 'Case 1' }).locator('.badge')).toHaveCount(0);
  for (let i = 0; i < ' = ;'.length; i++) await page.keyboard.press('Backspace');
  await expect(errors(page)).toHaveCount(0, { timeout: 30_000 });
  await expect(page.getByRole('button', { name: /^0 errors, 0 warnings/ })).toBeVisible();
});

test('leaves the code alone when underlining is turned off in Settings', async ({ page }) => {
  await openProblem(page, { source: CODE, tests: [{ id: 'a', input: '', expected: '0' }] });
  await page.getByRole('button', { name: 'Settings' }).click();
  await page.getByLabel('Underline errors and warnings as you type').uncheck();
  await page.keyboard.press('Escape');
  await typeAt(page, 4, ' = ;');
  await page.waitForTimeout(3000);
  await expect(errors(page)).toHaveCount(0);
});
