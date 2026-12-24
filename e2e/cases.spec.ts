import { expect, type Page } from '@playwright/test';
import { copyText, editorTab, openEditor, openProblem, runAll, test, verdicts } from './support';

const COUNT = `#include <cstdio>
int main() {
    long long bytes = 0, lines = 0, returns = 0;
    for (int c; (c = getchar()) != EOF; bytes++) lines += c == '\\n', returns += c == '\\r';
    printf("%lld bytes, %lld lines, %lld returns\\n", bytes, lines, returns);
}
`;

const field = (page: Page, number: number, label: 'Input' | 'Expected output') =>
  page.getByRole('region', { name: `Case ${number}`, exact: true }).locator('.case-text').filter({ hasText: label });
const box = (page: Page, number: number, label: 'Input' | 'Expected output' = 'Input') => field(page, number, label).getByRole('textbox');
const openButton = (page: Page, number: number, label: 'Input' | 'Expected output' = 'Input') => field(page, number, label).getByRole('button', { name: 'Open in editor' });
const tabNames = (page: Page) => page.locator('.editor-tab .tab-name').allTextContents();

async function paste(page: Page, number: number, text: string, label: 'Input' | 'Expected output' = 'Input') {
  await copyText(page, text);
  await box(page, number, label).focus();
  await page.keyboard.press('ControlOrMeta+V');
}

async function edit(page: Page, number: number, label: 'Input' | 'Expected output' = 'Input') {
  await openButton(page, number, label).click();
  await expect(page.locator('.editor .monaco-editor').first()).toHaveClass(/focused/);
}

test('a case of 2 million lines can be pasted, run, edited in the editor and cleared', async ({ page }) => {
  await openProblem(page, { source: COUNT, tests: [{ input: '', expected: '8000000 bytes, 2000000 lines, 0 returns' }] });
  await paste(page, 1, '123\n'.repeat(2_000_000));
  await expect(field(page, 1, 'Input').getByRole('status')).toHaveText('2,000,000 lines, 7.6 MB');
  await expect(openButton(page, 1)).toBeFocused();
  await page.keyboard.press('ControlOrMeta+Enter');
  await expect(page.locator('.case .badge')).toHaveText('Accepted', { timeout: 120_000 });
  expect(await tabNames(page)).toEqual(['main.cpp']);

  await edit(page, 1);
  await expect(editorTab(page, 'Case 1 input')).toHaveAttribute('aria-selected', 'true');
  await page.keyboard.type('45');
  await expect(field(page, 1, 'Input').locator('pre')).toContainText('45123');
  await editorTab(page, 'Case 1 input').getByRole('button', { name: 'Close Case 1 input' }).click();
  expect(await tabNames(page)).toEqual(['main.cpp']);
  await runAll(page);
  await expect(page.getByRole('region', { name: 'Case 1' })).toContainText('8000002');

  await field(page, 1, 'Input').getByRole('button', { name: 'Clear' }).click();
  await expect(box(page, 1)).toBeFocused();
  await expect(box(page, 1)).toHaveValue('');
});

test('a large paste goes where the cursor is, and undo takes it back', async ({ page }) => {
  await openEditor(page);
  await box(page, 1).fill('first\nsecond\nthird');
  await copyText(page, '7\n'.repeat(3000));
  await box(page, 1).focus();
  await box(page, 1).evaluate((element: HTMLTextAreaElement) => element.setSelectionRange(6, 13));
  await page.keyboard.press('ControlOrMeta+V');
  await expect(field(page, 1, 'Input').getByRole('status')).toHaveText('3,002 lines, 5.9 KB');
  await expect(field(page, 1, 'Input').locator('pre')).toHaveText(/^first\n7\n7\n/);
  await page.keyboard.press('ControlOrMeta+Z');
  await expect(box(page, 1)).toBeFocused();
  await expect(box(page, 1)).toHaveValue('first\nsecond\nthird');
});

test('Windows newlines become plain ones, and text past 8 MB is left out', async ({ page }) => {
  await openProblem(page, { source: COUNT, tests: [{ input: '' }, { input: '' }] });
  await paste(page, 1, '1\r\n'.repeat(2500));
  await expect(field(page, 1, 'Input').getByRole('status')).toHaveText('2,500 lines, 4.9 KB');
  await paste(page, 2, '6\n'.repeat(4.5 * 1024 * 1024));
  await expect(field(page, 2, 'Input').getByRole('status')).toHaveText('4,194,304 lines, 8 MB, the most a case can hold. Anything past that was left out.');
  await runAll(page);
  const printed = page.locator('.case pre.output');
  await expect(printed.nth(0)).toHaveText('5000 bytes, 2500 lines, 0 returns');
  await expect(printed.nth(1)).toHaveText('8388608 bytes, 4194304 lines, 0 returns');
});

test('a full case can still be edited from the top', async ({ page }) => {
  await openEditor(page);
  await paste(page, 1, '6\n'.repeat(4.5 * 1024 * 1024));
  await edit(page, 1);
  await page.keyboard.type('12');
  await expect(page.locator('.status-bar')).toContainText('Ln 1, Col 3');
  await expect(field(page, 1, 'Input').locator('pre')).toHaveText(/^126\n6\n/);
  await page.keyboard.press('ControlOrMeta+End');
  await page.keyboard.type('9');
  await expect(page.locator('.editor .view-lines')).not.toContainText('9');
});

test('typing past the limit leaves the text box alone until the cursor leaves it', async ({ page }) => {
  await openEditor(page);
  await paste(page, 1, '1\n'.repeat(2000));
  for (const key of ['2', 'Enter', '3', 'Enter']) await page.keyboard.press(key);
  await expect(box(page, 1)).toBeFocused();
  await expect(box(page, 1)).toHaveValue(`${'1\n'.repeat(2000)}2\n3\n`);
  await box(page, 1, 'Expected output').focus();
  await expect(field(page, 1, 'Input').getByRole('status')).toHaveText('2,002 lines, 3.9 KB');
  await expect(box(page, 1, 'Expected output')).toBeFocused();
});

test('tabs follow their cases, and a text cut down in the editor gets its box back', async ({ page }) => {
  page.on('dialog', (dialog) => void dialog.accept());
  await openEditor(page);
  await page.getByRole('button', { name: 'Add case' }).click();
  await paste(page, 1, '1\n'.repeat(2500));
  await paste(page, 2, '2\n'.repeat(2500), 'Expected output');
  await edit(page, 1);
  await edit(page, 2, 'Expected output');
  expect(await tabNames(page)).toEqual(['main.cpp', 'Case 1 input', 'Case 2 expected output']);

  await page.getByRole('region', { name: 'Case 1', exact: true }).getByRole('button', { name: 'Remove' }).click();
  expect(await tabNames(page)).toEqual(['main.cpp', 'Case 1 expected output']);
  await expect(page.locator('.editor .view-lines')).toContainText('222');
  await page.locator('.editor .view-lines').click();
  await page.keyboard.press('ControlOrMeta+A');
  await page.keyboard.type('42');
  await expect(box(page, 1, 'Expected output')).toHaveValue('42');
  await box(page, 1, 'Expected output').fill('43');
  await expect(page.locator('.editor .view-lines')).toHaveText('43');

  await page.getByRole('button', { name: 'New problem' }).click();
  expect(await tabNames(page)).toEqual(['main.cpp']);
  await expect(page.locator('.editor .view-lines')).toContainText('return 0;');
  await expect(box(page, 1, 'Expected output')).toHaveValue('');
});

test('the editor shows all of a very long line', async ({ page }) => {
  await openEditor(page);
  await paste(page, 1, `3\n${'5 '.repeat(100_000)}done\n9`);
  await edit(page, 1);
  await page.keyboard.press('ControlOrMeta+End');
  await expect(page.locator('.editor .view-lines')).toContainText('5 done');
});

test('output used as the expected output follows the same rule, and keeps the focus where it was', async ({ page }) => {
  await openProblem(page, { source: '#include <cstdio>\nint main() { for (int i = 0; i < 3000; i++) puts("1"); }\n', tests: [{ input: '' }] });
  await runAll(page);
  const use = page.getByRole('button', { name: 'Use as expected output' });
  await use.click();
  await expect(field(page, 1, 'Expected output').getByRole('status')).toHaveText('3,000 lines, 5.9 KB');
  await expect(use).toBeFocused();
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted']);
});

test.describe('on Windows', () => {
  test.use({ userAgent: 'Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/159.0.0.0 Safari/537.36' });

  test('lines typed in the editor end in a plain newline', async ({ page }) => {
    await openEditor(page);
    await page.getByRole('tablist', { name: 'Open files' }).getByRole('button', { name: 'New file' }).click();
    await expect(page.locator('.editor .monaco-editor').first()).toHaveClass(/focused/);
    for (const key of ['1', 'Enter', '2', 'Enter']) await page.keyboard.press(key);
    await page.getByRole('button', { name: 'Show the left side bar' }).click();
    await expect(page.getByRole('treeitem').filter({ hasText: 'in1' })).toHaveAttribute('title', 'in1, 4 characters');
  });
});
