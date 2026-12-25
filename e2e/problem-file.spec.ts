import { readFile } from 'node:fs/promises';
import { expect, type Page } from '@playwright/test';
import { editorTab, openEditor, openProblem, runAll, test, verdicts } from './support';

const SUM = '#include <bits/stdc++.h>\nint main() { double a, b; std::cin >> a >> b; std::cout << a + b; }\n';

const code = (page: Page) => page.locator('.editor .view-lines');
const name = (page: Page) => page.getByRole('textbox', { name: 'Problem name' });
const fields = (page: Page, n: number) => page.getByRole('region', { name: `Case ${n}`, exact: true }).getByRole('textbox');
const button = (page: Page, label: string) => page.locator('.titlebar').getByRole('button', { name: label, exact: true });

function answerDialogs(page: Page, answer: () => boolean) {
  const asked: string[] = [];
  page.on('dialog', (dialog) => {
    asked.push(dialog.message());
    void (answer() ? dialog.accept() : dialog.dismiss());
  });
  return asked;
}

async function choose(page: Page, open: () => Promise<void>, fileName: string, contents: string) {
  const chooser = page.waitForEvent('filechooser');
  await open();
  await (await chooser).setFiles({ name: fileName, mimeType: 'application/json', buffer: Buffer.from(contents) });
}

test('a whole problem downloads as one file, and opens again in a page that starts from nothing', async ({ page, context }) => {
  await openProblem(page, {
    source: SUM,
    checker: 'float',
    timeLimitMs: 1500,
    tests: [{ input: '0.1 0.2', expected: '0.3000001' }, { input: '2 2', expected: '5' }],
    files: { in1: '7 8' },
  });
  await name(page).fill('A. Sum of Two');
  const clicked = page.waitForEvent('download');
  await button(page, 'Download problem').click();
  const download = await clicked;
  expect(download.suggestedFilename()).toBe('A_Sum_of_Two.skeletal.json');
  const contents = await readFile(await download.path(), 'utf8');

  const pressed = page.waitForEvent('download');
  await page.keyboard.press('ControlOrMeta+Shift+S');
  expect(await readFile(await (await pressed).path(), 'utf8')).toBe(contents);

  const other = await context.newPage();
  await openEditor(other);
  await choose(other, () => button(other, 'Open').click(), 'sum.json', contents);
  await expect(name(other)).toHaveValue('A. Sum of Two');
  await expect(code(other)).toContainText('double a, b');
  await expect(fields(other, 2).nth(1)).toHaveValue('5');
  await expect(button(other, 'Undo')).toHaveCount(0);
  await runAll(other);
  expect(await verdicts(other)).toEqual(['Accepted', 'Wrong answer']);
  await other.getByRole('button', { name: 'Settings' }).click();
  await expect(other.getByLabel('Time limit')).toHaveValue('1500');
  await other.getByRole('button', { name: 'Done' }).click();
  await other.getByRole('button', { name: 'Show the left side bar' }).click();
  await other.getByRole('treeitem', { name: 'in1' }).click();
  await expect(code(other)).toHaveText('7 8');
});

test('New problem can be undone once, with the verdicts, the tabs and every file as they were', async ({ page }) => {
  let answer = false;
  const asked = answerDialogs(page, () => answer);
  await openProblem(page, { source: SUM, tests: [{ input: '1 2', expected: '3' }], files: { in1: 'one', in2: 'two' } });
  await runAll(page);
  await editorTab(page, 'in2').click();
  await button(page, 'New problem').dblclick();
  await expect(code(page)).toContainText('int main');
  await expect(fields(page, 1).nth(0)).toHaveValue('');
  expect(await verdicts(page)).toEqual([]);
  expect(asked).toEqual([]);

  await page.getByRole('tablist', { name: 'Open files' }).getByRole('button', { name: 'New file' }).click();
  await expect(editorTab(page, 'in1')).toHaveAttribute('aria-selected', 'true');
  await expect(code(page)).toHaveText('');
  await page.locator('.editor .monaco-editor.focused').waitFor();
  await page.keyboard.type('new');
  await button(page, 'Undo').click();
  await expect.poll(() => asked).toEqual(['Bring back the problem you had before? This clears the problem you have open now.']);
  await expect(code(page)).toHaveText('new');

  answer = true;
  await button(page, 'Undo').click();
  await expect(code(page)).toHaveText('two');
  await expect(fields(page, 1).nth(0)).toHaveValue('1 2');
  expect(await verdicts(page)).toEqual(['Accepted']);
  await editorTab(page, 'in1').click();
  await expect(code(page)).toHaveText('one');
  await page.keyboard.press('ControlOrMeta+Z');
  await expect(code(page)).toHaveText('one');
  await editorTab(page, 'main.cpp').click();
  await expect(code(page)).toContainText('double a, b');
  await expect(button(page, 'Undo')).toHaveCount(0);
});

test('a file that isn’t a problem changes nothing, and Ctrl+O can open one that is', async ({ page }) => {
  const asked = answerDialogs(page, () => true);
  await openProblem(page, { source: SUM, tests: [{ input: '1 2', expected: '3' }] });
  await choose(page, () => button(page, 'Open').click(), 'notes.json', '{"a": 1}');
  await expect.poll(() => asked).toEqual(['Skeletal can’t open notes.json. It isn’t a problem saved with Download problem.']);
  await expect(code(page)).toContainText('double a, b');
  await expect(button(page, 'Undo')).toHaveCount(0);

  const contents = JSON.stringify({ kind: 'skeletal-problem', version: 1, name: 'B', source: 'int main() {}', files: { 'no/slash': '' } });
  await choose(page, () => page.keyboard.press('ControlOrMeta+O'), 'b.json', contents);
  await expect.poll(() => asked.at(-1)).toBe('Opened b.json, but some of it was left out: 1 file.');
  await expect(code(page)).toHaveText('int main() {}');
  await button(page, 'Undo').click();
  await expect(code(page)).toContainText('double a, b');
});

test('leaving still asks while a problem can be brought back', async ({ page }) => {
  const asked: string[] = [];
  page.on('dialog', (dialog) => {
    asked.push(dialog.type());
    void dialog.accept();
  });
  await openProblem(page, { source: SUM, tests: [{ input: '1 2', expected: '3' }] });
  await button(page, 'New problem').click();
  await page.reload();
  expect(asked).toEqual(['beforeunload']);
  await expect(button(page, 'Undo')).toHaveCount(0);
});
