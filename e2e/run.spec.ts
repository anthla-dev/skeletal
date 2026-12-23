import { expect } from '@playwright/test';
import { openProblem, runAll, test, verdicts } from './support';

const SUM = `#include <bits/stdc++.h>
using namespace std;
int main() {
    long long a, b;
    cin >> a >> b;
    cout << a + b << '\\n';
}
`;

test('runs every case and shows each verdict, with the diff of a wrong answer', async ({ page }) => {
  await openProblem(page, { source: SUM, tests: [{ id: 'a', input: '1 2', expected: '3' }, { id: 'b', input: '5 5', expected: '11' }] });
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted', 'Wrong answer']);
  const wrong = page.getByRole('region', { name: 'Case 2' });
  await expect(wrong).toContainText('11');
  await expect(wrong).toContainText('10');
});

test('marks a compile error in the editor and shows the compiler’s message', async ({ page }) => {
  await openProblem(page, { source: 'int main() {\n    return undefined_name;\n}\n', tests: [{ id: 'a', input: '', expected: null }] });
  await runAll(page);
  await expect(page.locator('.monaco-editor .squiggly-error').first()).toBeVisible();
  await expect(page.getByRole('tabpanel').filter({ hasText: 'undefined_name' }).first()).toBeVisible();
});

test('keeps the code and the cases after a reload', async ({ page }) => {
  await openProblem(page, { source: SUM, tests: [{ id: 'a', input: '1 2', expected: '3' }] });
  const input = page.getByRole('region', { name: 'Case 1' }).locator('textarea').first();
  await input.fill('40 2');
  await expect(page.locator('.save-warning')).toHaveCount(0);
  await page.waitForTimeout(800);
  await page.reload();
  await expect(page.getByRole('region', { name: 'Case 1' }).locator('textarea').first()).toHaveValue('40 2');
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Wrong answer']);
});

test('stops a run that never ends', async ({ page }) => {
  await openProblem(page, {
    source: 'int main() { volatile unsigned long long x = 0; for (;;) x++; }\n',
    timeLimitMs: 10_000,
    tests: [{ id: 'a', input: '', expected: null }],
  });
  await page.getByRole('button', { name: /Run all cases/ }).click();
  await expect(page.locator('.badge.running')).toBeVisible();
  await page.getByRole('button', { name: 'Stop' }).click();
  await expect(page.locator('.run.stop')).toHaveCount(0);
  expect(await verdicts(page)).toEqual(['Stopped']);
});
