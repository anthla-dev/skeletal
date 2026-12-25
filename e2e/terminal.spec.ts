import { expect } from '@playwright/test';
import { expectNoProblems, openProblem, pasteCode, test } from './support';

type Page = Parameters<typeof openProblem>[0];

interface Body {
  options: { userArguments: string; executeParameters?: { stdin: string } };
}

async function fakeExplorer(page: Page, printed: string) {
  const bodies: Body[] = [];
  await page.route('https://godbolt.org/api/compiler/**', async (route) => {
    const body = route.request().postDataJSON() as Body;
    bodies.push(body);
    const run = body.options.executeParameters !== undefined;
    await route.fulfill({
      status: 200,
      contentType: 'application/json',
      headers: { 'access-control-allow-origin': '*' },
      body: JSON.stringify(run
        ? { code: 0, didExecute: true, stdout: [{ text: printed }], stderr: [], execTime: '3', buildResult: { code: 0, stdout: [], stderr: [] } }
        : { code: 0, stdout: [], stderr: [] }),
    });
  });
  return bodies;
}

async function compileAndRun(page: Page) {
  await openProblem(page, { source: 'int main() {}\n', tests: [{ input: '' }], files: { in1: '21\n' } });
  await page.getByRole('tab', { name: 'Terminal' }).click();
  await page.locator('.xterm').click();
  await page.keyboard.type('g++ main.cpp -o main && ./main < in1');
  await page.keyboard.press('Enter');
}

test('compiles and runs on Compiler Explorer from the terminal', async ({ page }) => {
  const bodies = await fakeExplorer(page, '42');
  await compileAndRun(page);
  await expect(page.locator('.xterm-rows')).toContainText('42');
  expect(bodies).toHaveLength(2);
});

test('types the g++ command from the shortcut or the button, and follows changes made in Settings', async ({ page }) => {
  const bodies = await fakeExplorer(page, '42');
  await openProblem(page, { source: 'int main() {}\n', tests: [{ input: '' }] });
  const terminal = page.locator('.xterm-rows');
  await page.getByRole('button', { name: 'Hide the bottom panel' }).click();
  await expect(terminal).toBeHidden();
  await page.locator('.monaco-editor').first().click();
  await page.keyboard.press('ControlOrMeta+Shift+B');
  await expect(terminal).toContainText('-o main');
  expect(bodies).toHaveLength(0);
  await page.keyboard.press('Enter');
  await expect.poll(() => bodies.map((body) => body.options.userArguments)).toEqual([
    '-std=c++20 -O2 -Wall -Wextra -Wshadow -DLOCAL -D_GLIBCXX_DEBUG -fsanitize=address,undefined -g',
  ]);

  await page.getByRole('button', { name: 'Settings' }).click();
  await page.getByLabel('g++ command', { exact: true }).fill('g++ -O2\n-Wconversion\nmain.cpp -o main');
  await page.getByRole('button', { name: 'Done' }).click();
  await page.getByRole('button', { name: 'Type your g++ command' }).click();
  await expect(terminal).toContainText('$ g++ -O2 -Wconversion main.cpp -o main');
});

test('types the command that runs the program on in1, once there is an in1, and waits for Enter', async ({ page }) => {
  const bodies = await fakeExplorer(page, '42');
  await openProblem(page, { source: 'int main() {}\n', tests: [{ input: '' }] });
  const terminal = page.locator('.xterm-rows');
  const button = page.getByRole('button', { name: 'Test in1' });
  await expect(button).toBeDisabled();
  await expect(button).toHaveAttribute('title', 'Add in1 first, with + beside main.cpp');
  await page.locator('.editor-tabs').getByRole('button', { name: 'New file' }).click();
  await pasteCode(page, '21');
  await expect(button).toBeEnabled();

  await button.click();
  await expect(terminal).toContainText('$ ./main < in1');
  await expect(terminal).not.toContainText('No such file or directory');
  await page.keyboard.press('Enter');
  await expect(terminal).toContainText('./main: No such file or directory (compile it first, with g++)');
  await page.getByRole('button', { name: 'Type your g++ command' }).click();
  await button.click();
  await expect(terminal).toContainText('-o main && ./main < in1');
  expect(bodies).toHaveLength(0);
  await page.keyboard.press('Enter');
  await expect(terminal).toContainText('42');
  await button.click();
  await page.keyboard.press('Enter');
  await expect.poll(() => bodies.map((body) => body.options.executeParameters?.stdin)).toEqual([undefined, '21', '21']);
  await expectNoProblems(page, 'after a run on in1');

  await page.keyboard.type('rm in1');
  await page.keyboard.press('Enter');
  await expect(button).toBeDisabled();
});

test('takes the keyboard as soon as a button types a command, so that Enter runs it', async ({ page }) => {
  await openProblem(page, { source: 'int main() {}\n', files: { in1: '' }, tests: [{ input: '' }] });
  await expect(page.locator('.xterm-rows')).toContainText('$');
  for (const name of ['Type your g++ command', 'Test in1']) {
    const button = page.getByRole('button', { name });
    await button.focus();
    expect(await button.evaluate((b: HTMLElement) => {
      b.click();
      return document.activeElement?.className;
    })).toBe('xterm-helper-textarea');
  }
  await expect(page.locator('.xterm-rows')).toContainText('-o main && ./main < in1');
});

test('keeps a program that queries the terminal from typing at the prompt', async ({ page }) => {
  await fakeExplorer(page, '\x1b]10;?\x07\x1b]4;1;?\x07\x1bP$qm\x1b\\printed');
  await compileAndRun(page);
  await expect(page.locator('.xterm-rows')).toContainText('printed');
  await page.keyboard.type('echo fine');
  await expect(page.locator('.xterm-rows')).toContainText('$ echo fine');
});
