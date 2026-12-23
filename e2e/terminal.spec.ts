import { expect, test } from '@playwright/test';
import { openProblem } from './support';

type Page = Parameters<typeof openProblem>[0];

interface Body {
  options: { executeParameters?: { stdin: string } };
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

test('keeps a program that queries the terminal from typing at the prompt', async ({ page }) => {
  await fakeExplorer(page, '\x1b]10;?\x07\x1b]4;1;?\x07\x1bP$qm\x1b\\printed');
  await compileAndRun(page);
  await expect(page.locator('.xterm-rows')).toContainText('printed');
  await page.keyboard.type('echo fine');
  await expect(page.locator('.xterm-rows')).toContainText('$ echo fine');
});
