import { readFile } from 'node:fs/promises';
import { expect, type Page } from '@playwright/test';
import { openProblem, runAll, test, verdicts } from './support';

const SOURCE = '#include <bits/stdc++.h>\nint main() { int a, b; std::cin >> a >> b; std::cout << a + b; }\n';

async function breakDrawing(page: Page) {
  const mend = await page.evaluateHandle(() => {
    const { setAttribute } = Element.prototype;
    Element.prototype.setAttribute = function (name, value) {
      if (name === 'aria-selected') throw new Error('forced by a test');
      setAttribute.call(this, name, value);
    };
    return () => {
      Element.prototype.setAttribute = setAttribute;
    };
  });
  await page.getByRole('button', { name: 'Show the left side bar' }).click();
  return () => mend.evaluate((restore) => restore());
}

test('an error while the page draws keeps the work: the code downloads, and trying again brings everything back', async ({ page }) => {
  await openProblem(page, { source: SOURCE, tests: [{ input: '1 2', expected: '3' }, { input: '4 5', expected: '9' }], files: { in1: '7 8' } });
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted', 'Accepted']);
  const mend = await breakDrawing(page);

  const alert = page.locator('.recovery').getByRole('alert');
  await expect(alert).toContainText('Your code, cases and files are still here');
  await expect(page.locator('.recovery pre')).toContainText('Error: forced by a test');
  await expect(page.locator('.titlebar')).toHaveCount(0);

  const clicked = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Download .cpp' }).click();
  expect(await readFile(await (await clicked).path(), 'utf8')).toBe(SOURCE);
  const pressed = page.waitForEvent('download');
  await page.keyboard.press('ControlOrMeta+S');
  expect(await readFile(await (await pressed).path(), 'utf8')).toBe(SOURCE);

  const asked: string[] = [];
  page.on('dialog', (dialog) => {
    asked.push(dialog.type());
    void dialog.dismiss();
  });
  await page.reload({ timeout: 3000 }).catch(() => undefined);
  await expect.poll(() => asked).toEqual(['beforeunload']);
  await expect(alert).toBeVisible();

  await page.getByRole('button', { name: 'Try again' }).click();
  await expect(alert).toBeVisible();
  await mend();
  await page.getByRole('button', { name: 'Try again' }).click();
  await expect(page.locator('.editor .view-lines')).toContainText('std::cout << a + b');
  await expect(page.getByRole('button', { name: 'Show the left side bar' })).toBeVisible();
  const fields = page.getByRole('region', { name: 'Case 2', exact: true }).getByRole('textbox');
  await expect(fields.nth(0)).toHaveValue('4 5');
  await expect(fields.nth(1)).toHaveValue('9');
  expect(await verdicts(page)).toEqual([]);
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted', 'Accepted']);
});

test('a page whose module doesn’t arrive says so', async ({ page }) => {
  await page.route('**/assets/page-*.wasm', (route) => route.abort());
  await page.goto('/');
  await expect(page.getByRole('alert')).toContainText('Skeletal couldn’t start');
});

test('a browser that can’t start the page says so', async ({ page }) => {
  await page.addInitScript(() => {
    Object.defineProperty(window, 'innerWidth', { get: () => { throw new Error('no window here'); } });
  });
  await page.goto('/');
  await expect(page.getByRole('alert')).toContainText('Skeletal couldn’t start');
  await expect(page.locator('.recovery pre')).toContainText('Error: no window here');
});
