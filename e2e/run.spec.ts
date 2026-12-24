import { readFileSync } from 'node:fs';
import { expect } from '@playwright/test';
import { openEditor, openProblem, runAll, test, verdicts } from './support';

const SUM = `#include <bits/stdc++.h>
using namespace std;
int main() {
    long long a, b;
    cin >> a >> b;
    cout << a + b << '\\n';
}
`;

test('runs every case and shows each verdict, with the diff of a wrong answer', async ({ page }) => {
  await openProblem(page, { source: SUM, tests: [{ input: '1 2', expected: '3' }, { input: '5 5', expected: '11' }] });
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted', 'Wrong answer']);
  const wrong = page.getByRole('region', { name: 'Case 2' });
  await expect(wrong).toContainText('11');
  await expect(wrong).toContainText('10');
});

test('marks a compile error in the editor and shows the compiler’s message', async ({ page }) => {
  await openProblem(page, { source: 'int main() {\n    return undefined_name;\n}\n', tests: [{ input: '' }] });
  await runAll(page);
  await expect(page.locator('.monaco-editor .squiggly-error').first()).toBeVisible();
  await expect(page.getByRole('tabpanel').filter({ hasText: 'undefined_name' }).first()).toBeVisible();
});

test('downloads the code as it is in the editor, without asking anything', async ({ page }) => {
  const asked: string[] = [];
  page.on('dialog', (dialog) => {
    asked.push(dialog.type());
    void dialog.accept();
  });
  await openProblem(page, { source: SUM, tests: [{ input: '1 2', expected: '3' }] });
  await page.getByLabel('Problem name').fill('A. Sum');
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: 'Download .cpp' }).click()]);
  expect(download.suggestedFilename()).toBe('A_Sum.cpp');
  expect(readFileSync(await download.path(), 'utf8')).toBe(SUM);
  expect(asked).toEqual([]);
});

test('asks before a reload when there is work to lose, and then starts over', async ({ page }) => {
  await openProblem(page, { source: SUM, tests: [{ input: '1 2', expected: '3' }] });
  await page.getByRole('button', { name: 'Settings' }).click();
  await page.getByLabel('Font size').fill('20');
  await page.getByRole('button', { name: 'Done' }).click();

  const asked: string[] = [];
  page.on('dialog', (dialog) => {
    asked.push(dialog.type());
    void dialog.accept();
  });
  await page.reload();
  expect(asked).toEqual(['beforeunload']);
  const input = page.getByRole('region', { name: 'Case 1' }).getByRole('textbox').first();
  await expect(input).toHaveValue('');
  await expect(page.locator('.editor .view-lines')).toContainText('return 0;');
  await page.getByRole('button', { name: 'Settings' }).click();
  await expect(page.getByLabel('Font size')).not.toHaveValue('20');

  await page.reload();
  expect(asked).toHaveLength(1);
});

test('reads keys through a text box, so that Chrome won’t unload an idle tab with code in it', async ({ page }) => {
  await openEditor(page);
  await page.locator('.editor .view-lines').click();
  expect(await page.evaluate(() => document.activeElement?.tagName)).toBe('TEXTAREA');
});

test('stores nothing, and deletes what earlier versions stored', async ({ page }) => {
  const stored = () => page.evaluate(async () => ({ local: localStorage.length, session: sessionStorage.length, databases: (await indexedDB.databases()).length }));
  await page.goto('/docs');
  await page.evaluate(() => new Promise<void>((resolve, reject) => {
    localStorage.setItem('skeletal.settings', '{"tabSize":2}');
    const request = indexedDB.open('skeletal-workspace', 1);
    request.onsuccess = () => {
      request.result.close();
      resolve();
    };
    request.onerror = () => reject(request.error);
  }));
  expect(await stored()).toEqual({ local: 1, session: 0, databases: 1 });
  await openProblem(page, { source: SUM, tests: [{ input: '1 2', expected: '3' }], files: { in1: '40 2\n' } });
  await runAll(page);
  await page.locator('.xterm').click();
  await page.keyboard.type('echo 5 > in2');
  await page.keyboard.press('Enter');
  await page.waitForTimeout(1000);
  expect(await stored()).toEqual({ local: 0, session: 0, databases: 0 });
});

test('stops a run that never ends', async ({ page }) => {
  await openProblem(page, {
    source: 'int main() { volatile unsigned long long x = 0; for (;;) x++; }\n',
    timeLimitMs: 10_000,
    tests: [{ input: '' }],
  });
  await page.getByRole('button', { name: /Run all cases/ }).click();
  await expect(page.locator('.badge.running')).toBeVisible();
  await page.getByRole('button', { name: 'Stop' }).click();
  await expect(page.locator('.run.stop')).toHaveCount(0);
  expect(await verdicts(page)).toEqual(['Stopped']);
});
