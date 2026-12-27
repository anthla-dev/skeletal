import { expect, type Page } from '@playwright/test';
import { editorTab, expectNoProblems, fakeGcc, openEditor, openProblem, openStart, runAll, test, verdicts } from './support';

const sash = (page: Page, name: string) => page.getByRole('separator', { name: `Resize the ${name}` });

const sizeOf = async (page: Page, name: string) => Number(await sash(page, name).getAttribute('aria-valuenow'));

const EVERY_RESULT = `#include <bits/stdc++.h>
int main() {
    int x, unused;
    std::cin >> x;
    std::cerr << "a note";
    if (x == 3) std::abort();
    if (x == 4) for (volatile int i = 0;; i++);
    for (int i = 0; i < (x == 2 ? 1 : 100); i++) std::cout << x << " " << i << "\\n";
}
`;

test('has nothing that axe objects to, whatever is open', async ({ page, browserName }) => {
  test.skip(browserName === 'firefox', 'Firefox 162 crashes when axe looks at Settings after a change there');
  await page.setViewportSize({ width: 1280, height: 4000 });
  await fakeGcc(page, (stdin) => (stdin === '5' ? null : { stdout: [{ text: '1' }], stderr: [{ text: 'a note' }] }));
  await openStart(page);
  await expectNoProblems(page, 'at the start');

  const hundred = (x: number) => Array.from({ length: 100 }, (_, i) => `${x} ${i}`).join('\n');
  await openProblem(page, {
    source: EVERY_RESULT,
    timeLimitMs: 100,
    tests: [{ input: '1', expected: hundred(1) }, { input: '2', expected: hundred(1) }, { input: '3', expected: '3' }, { input: '4', expected: '4' }, { input: '5' }],
    files: { 'lib.h': '', 'in1': '5\n' },
  });
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted', 'Wrong answer', 'Runtime error', 'Time limit exceeded', 'Ran without a check']);
  for (const summary of await page.locator('.result summary').all()) await summary.click();
  await expectNoProblems(page, 'with every kind of result');
  for (const summary of await page.locator('.result summary').all()) await summary.click();
  const askGcc = page.getByRole('button', { name: 'Check with GCC 14.2' });
  await askGcc.last().click();
  await askGcc.first().click();
  await expect(page.locator('.gcc .badge')).toHaveText(['Wrong answer', 'Running on godbolt.org']);
  await expectNoProblems(page, 'with an answer from GCC, and while it runs');
  await page.getByRole('tab', { name: 'Output' }).click();
  await page.getByRole('button', { name: 'Show the left side bar' }).click();
  await expectNoProblems(page, 'with the compiler output, the Explorer and several tabs');

  await page.getByRole('tab', { name: 'Terminal' }).click({ button: 'right' });
  await expect(page.getByRole('menu')).toBeVisible();
  await expectNoProblems(page, 'with the menu of a panel');
  await page.keyboard.press('Escape');
  for (const name of ['bottom panel', 'left side bar', 'right side bar']) await page.getByRole('button', { name: `Hide the ${name}` }).click();
  await expectNoProblems(page, 'with every panel folded away');

  await page.getByRole('button', { name: 'Import' }).click();
  await expectNoProblems(page, 'while importing');
  await page.keyboard.press('Escape');
  await page.getByRole('button', { name: 'Settings' }).click();
  await expectNoProblems(page, 'in Settings');
  await page.getByRole('button', { name: 'Edit template' }).click();
  await expectNoProblems(page, 'while editing the template');
});

test('has a documentation page that axe has nothing against, on a screen and on a phone', async ({ page }) => {
  await page.goto('/docs');
  await expect(page.getByRole('heading', { name: 'Skeletal documentation' })).toBeVisible();
  await expectNoProblems(page, 'on a screen');
  await page.setViewportSize({ width: 390, height: 800 });
  await expectNoProblems(page, 'on a phone');
});

test('lets the keyboard resize the panels, within their limits', async ({ page }) => {
  await openEditor(page);
  const width = async () => Math.round((await page.locator('.area-right').boundingBox())?.width ?? 0);
  const before = await sizeOf(page, 'right side bar');
  expect(await width()).toBe(before);
  await sash(page, 'right side bar').press('ArrowLeft');
  await sash(page, 'right side bar').press('ArrowLeft');
  await sash(page, 'right side bar').press('ArrowRight');
  expect(await sizeOf(page, 'right side bar')).toBe(before + 20);
  expect(await width()).toBe(before + 20);
  await sash(page, 'right side bar').press('Home');
  expect(await width()).toBe(220);
  await sash(page, 'right side bar').press('ArrowRight');
  expect(await width()).toBe(220);
  await sash(page, 'right side bar').press('End');
  expect(String(await width())).toBe(await sash(page, 'right side bar').getAttribute('aria-valuemax'));
  expect((await page.locator('.editor-card').boundingBox())?.width).toBeGreaterThanOrEqual(320);

  const height = await sizeOf(page, 'bottom panel');
  await sash(page, 'bottom panel').press('ArrowUp');
  expect(await sizeOf(page, 'bottom panel')).toBe(height + 20);
  await page.getByRole('button', { name: 'Hide the bottom panel' }).click();
  await expect(sash(page, 'bottom panel')).toHaveCount(0);
});

test('lets the keyboard reach every tab, file and menu item', async ({ page }) => {
  await openProblem(page, { source: 'int main() {}\n', tests: [{ input: '' }], files: { 'in1': '1\n', 'in2': '2\n' } });
  const editor = page.locator('.editor .monaco-editor textarea').first();
  await editorTab(page, 'main.cpp').focus();
  await page.keyboard.press('ArrowRight');
  await page.keyboard.press('ArrowRight');
  await expect(editorTab(page, 'in2')).toBeFocused();
  await expect(editorTab(page, 'main.cpp')).toHaveAttribute('aria-selected', 'true');
  await page.keyboard.press('Enter');
  await expect(editorTab(page, 'in2')).toHaveAttribute('aria-selected', 'true');
  await expect(editor).toBeFocused();

  page.on('dialog', (dialog) => void dialog.accept());
  await editorTab(page, 'in2').focus();
  await page.keyboard.press('Delete');
  await expect(editorTab(page, 'in2')).toHaveCount(0);
  await expect(page.getByRole('tab', { selected: true }).and(page.locator('.editor-tab'))).toBeFocused();
  await editorTab(page, 'main.cpp').focus();
  await page.keyboard.press('ArrowLeft');
  await expect(editorTab(page, 'in1')).toBeFocused();

  await page.getByRole('button', { name: 'Show the left side bar' }).click();
  await page.getByRole('treeitem', { name: 'main.cpp' }).focus();
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  await expect(editorTab(page, 'in1')).toHaveAttribute('aria-selected', 'true');
  await expect(editor).toBeFocused();

  await page.getByRole('tab', { name: 'Terminal' }).focus();
  await page.keyboard.press('ArrowLeft');
  await expect(page.getByRole('tab', { name: 'Output' })).toBeFocused();
  await page.getByRole('tab', { name: 'Output' }).click({ button: 'right' });
  await expect(page.getByRole('menuitem', { name: 'Move to the left side bar' })).toBeFocused();
  await page.keyboard.press('ArrowDown');
  await page.keyboard.press('Enter');
  await expect(page.getByRole('region', { name: 'Right side bar' }).getByRole('tab', { name: 'Output' })).toBeVisible();
});

test('lets the keyboard out of the editor and the terminal', async ({ page }) => {
  await openStart(page);
  const editor = page.locator('.editor .monaco-editor textarea').first();
  await expect(editor).toBeFocused();
  await page.keyboard.press('Tab');
  await expect(editor).toBeFocused();
  await page.keyboard.press(process.platform === 'darwin' ? 'Control+Shift+M' : 'Control+M');
  await page.keyboard.press('Tab');
  await expect(sash(page, 'bottom panel')).toBeFocused();
  await page.keyboard.press('Shift+Tab');
  await expect(editor).toBeFocused();

  await page.locator('.xterm').click();
  await expect(page.getByRole('textbox', { name: 'Terminal input' })).toBeFocused();
  await page.keyboard.press('Control+Backquote');
  await expect(editor).toBeFocused();
});
