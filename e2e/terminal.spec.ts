import { expect } from '@playwright/test';
import { openProblem, test } from './support';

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
  await openProblem(page, { source: 'int main() {}\n', tests: [{ id: 'a', input: '', expected: null }], files: { in1: '21\n' } });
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

test('types the saved g++ command from the shortcut or the button, and keeps changes made in Settings', async ({ page }) => {
  const bodies = await fakeExplorer(page, '42');
  await openProblem(page, { source: 'int main() {}\n', tests: [{ id: 'a', input: '', expected: null }] });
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
  await page.reload();
  await page.getByRole('button', { name: 'Type your g++ command' }).click();
  await expect(terminal).toContainText('$ g++ -O2 -Wconversion main.cpp -o main');
});

test('keeps a program that queries the terminal from typing at the prompt', async ({ page }) => {
  await fakeExplorer(page, '\x1b]10;?\x07\x1b]4;1;?\x07\x1bP$qm\x1b\\printed');
  await compileAndRun(page);
  await expect(page.locator('.xterm-rows')).toContainText('printed');
  await page.keyboard.type('echo fine');
  await expect(page.locator('.xterm-rows')).toContainText('$ echo fine');
});
