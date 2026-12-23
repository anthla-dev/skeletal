import { expect, test } from '@playwright/test';
import { openProblem } from './support';

test('compiles and runs on Compiler Explorer from the terminal', async ({ page }) => {
  const bodies: { options: { executeParameters?: { stdin: string } } }[] = [];
  await page.route('https://godbolt.org/api/compiler/**', async (route) => {
    const body = route.request().postDataJSON();
    bodies.push(body);
    const run = body.options.executeParameters !== undefined;
    await route.fulfill({
      status: 200,
      contentType: 'application/json',
      headers: { 'access-control-allow-origin': '*' },
      body: JSON.stringify(run
        ? { code: 0, didExecute: true, stdout: [{ text: '42' }], stderr: [], execTime: '3', buildResult: { code: 0, stdout: [], stderr: [] } }
        : { code: 0, stdout: [], stderr: [] }),
    });
  });
  await openProblem(page, { source: 'int main() {}\n', tests: [{ id: 'a', input: '', expected: null }], files: { in1: '21\n' } });
  await page.getByRole('tab', { name: 'Terminal' }).click();
  await page.locator('.xterm').click();
  await page.keyboard.type('g++ main.cpp -o main && ./main < in1');
  await page.keyboard.press('Enter');
  await expect(page.locator('.xterm-rows')).toContainText('42');
  expect(bodies).toHaveLength(2);
});
