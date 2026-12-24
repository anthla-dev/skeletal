import { expect, type Page } from '@playwright/test';
import { openProblem, test } from './support';

const PROBLEM = { source: 'int main() {}\n', tests: [{ input: '1', expected: '1' }] };

const tabNames = (page: Page) => page.locator('.editor-tab .tab-name').allTextContents();
const tab = (page: Page, name: string) => page.locator('.editor-tab').filter({ hasText: name });
const code = (page: Page) => page.locator('.editor .view-lines');

test('closing a tab deletes its file, and asks first when there is something in it', async ({ page }) => {
  const asked: string[] = [];
  let answer = false;
  page.on('dialog', (dialog) => {
    asked.push(dialog.message());
    void (answer ? dialog.accept() : dialog.dismiss());
  });
  await openProblem(page, PROBLEM);
  const add = page.locator('.editor-tabs').getByRole('button', { name: 'New file' });

  await add.click();
  await tab(page, 'in1').getByRole('button', { name: 'Delete in1' }).click();
  expect(await tabNames(page)).toEqual(['main.cpp']);
  expect(asked).toEqual([]);

  await add.click();
  await expect(page.locator('.editor .monaco-editor').first()).toHaveClass(/focused/);
  await page.keyboard.type('secret');
  await expect(code(page)).toHaveText('secret');
  await tab(page, 'in1').getByRole('button', { name: 'Delete in1' }).click();
  expect(asked).toEqual(["Delete in1? It can't be brought back."]);
  expect(await tabNames(page)).toEqual(['main.cpp', 'in1']);

  answer = true;
  await tab(page, 'in1').click({ button: 'middle' });
  expect(await tabNames(page)).toEqual(['main.cpp']);
  await expect(code(page)).toHaveText(/main/);

  await add.click();
  await expect(tab(page, 'in1')).toHaveAttribute('aria-selected', 'true');
  await expect(code(page)).toHaveText('');
  await page.keyboard.press('ControlOrMeta+Z');
  await expect(code(page)).toHaveText('');
  await tab(page, 'in1').getByRole('button', { name: 'Delete in1' }).press('Enter');
  expect(await tabNames(page)).toEqual(['main.cpp']);
  expect(asked).toHaveLength(2);
});

test('the Explorer can be turned off, and then every file has a tab', async ({ page }) => {
  const names = ['gen.cpp', ...Array.from({ length: 15 }, (_, i) => `in${i + 1}`)];
  await openProblem(page, PROBLEM);
  await page.locator('.xterm').click();
  await page.keyboard.type(names.map((name) => `echo 1 > ${name}`).join('; '));
  await page.keyboard.press('Enter');
  await expect(page.locator('.xterm-rows')).toContainText('$ echo 1 > gen.cpp');
  expect(await tabNames(page)).toEqual(['main.cpp']);
  await expect(page.locator('.area-left')).toBeVisible();

  await page.getByRole('button', { name: 'Settings' }).click();
  await page.getByRole('checkbox', { name: /^Explorer/ }).uncheck();
  await page.getByRole('button', { name: 'Done' }).click();
  await expect(page.locator('.area-left')).toHaveCount(0);
  expect(await tabNames(page)).toEqual(['main.cpp', ...names]);
  expect(await page.locator('.tab-name').evaluateAll((all) => all.filter((name) => name.scrollWidth > name.clientWidth).length)).toBe(0);
  await tab(page, 'in7').click();
  expect(await tabNames(page)).toEqual(['main.cpp', ...names]);

  await page.getByRole('button', { name: 'Settings' }).click();
  await page.getByRole('checkbox', { name: /^Explorer/ }).check();
  await page.getByRole('button', { name: 'Done' }).click();
  await expect(page.getByRole('tree', { name: 'Files' })).toBeVisible();
});
