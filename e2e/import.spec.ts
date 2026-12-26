import { expect, type Page } from '@playwright/test';
import { CONTEST_PAGE, PROBLEM_PAGE } from './codeforces-page';
import { openEditor, pasteCode, test, turnOnPanels } from './support';

const CONTEST = 'https://codeforces.com/contest/4';

const name = (page: Page) => page.getByRole('textbox', { name: 'Problem name' });
const fields = (page: Page, n: number) => page.getByRole('region', { name: `Case ${n}`, exact: true }).getByRole('textbox');
const dialog = (page: Page) => page.getByRole('dialog', { name: 'Import a problem from Codeforces' });
const code = (page: Page) => page.locator('.editor .view-lines');

test.beforeEach(async ({ context }) => {
  await context.route('https://codeforces.com/**', (route) => route.fulfill({ contentType: 'text/html; charset=utf-8', body: route.request().url().endsWith('/problems') ? CONTEST_PAGE : PROBLEM_PAGE }));
});

async function openDialog(page: Page) {
  await page.locator('.titlebar').getByRole('button', { name: 'Import' }).click();
  await expect(dialog(page)).toBeVisible();
}

async function clickBookmark(page: Page, address: string) {
  await page.evaluate((href) => {
    const link = document.body.appendChild(document.createElement('a'));
    link.href = href;
    link.textContent = 'the bookmark';
    link.style.cssText = 'position: fixed; top: 0; right: 0';
  }, address);
  const opened = page.context().waitForEvent('page');
  await page.getByText('the bookmark').click();
  return opened;
}

test('a bookmark brings a problem into a new tab, which forgets the link and runs nothing', async ({ page, context }) => {
  await openEditor(page);
  await openDialog(page);
  const bookmark = dialog(page).getByRole('link', { name: 'Import into Skeletal' });
  await bookmark.click();
  await expect(dialog(page).getByRole('alert')).toContainText('Drag the link to your bookmarks bar');
  const address = await bookmark.getAttribute('href') ?? '';

  const problem = await context.newPage();
  await problem.goto(`${CONTEST}/problem/A`);
  const tab = await clickBookmark(problem, address);
  await expect(name(tab)).toHaveValue('A. Watermelon & Co', { timeout: 60_000 });
  await turnOnPanels(tab);
  await expect(fields(tab, 1).nth(0)).toHaveValue('8\n1 2');
  await expect(fields(tab, 1).nth(1)).toHaveValue('YES');
  await expect(fields(tab, 2).nth(0)).toHaveValue('3\n\n  a < b\n7');
  await expect(tab.getByRole('region', { name: 'Case 3', exact: true })).toHaveCount(0);
  await expect(tab.locator('.strip')).toContainText('Not run yet');
  expect(tab.url()).toBe(page.url());
  await tab.getByRole('button', { name: 'Settings' }).click();
  await expect(tab.getByLabel('Time limit')).toHaveValue('1500');
  await expect(tab.getByLabel('Memory limit')).toHaveValue('64');
  await expect(tab.getByLabel('Compare output')).toHaveValue('tokens_ci');

  const all = await context.newPage();
  await all.goto(`${CONTEST}/problems`);
  await all.evaluate(() => scrollTo(0, document.body.scrollHeight));
  const second = await clickBookmark(all, address);
  await expect(name(second)).toHaveValue('B. Second', { timeout: 60_000 });
});

test('a copied page is imported as it is pasted, and Undo brings back what was there', async ({ page, context }) => {
  const problem = await context.newPage();
  await problem.goto(`${CONTEST}/problem/A`);
  await openEditor(page);
  await pasteCode(page, 'int main() { return 42; }');

  await openDialog(page);
  const box = dialog(page).getByRole('textbox');
  await box.fill('just some text');
  await dialog(page).getByRole('button', { name: 'Import' }).click();
  await expect(dialog(page).getByRole('alert')).toContainText('finds no problem in this text');
  await expect(dialog(page).getByRole('checkbox', { name: 'Keep the code' })).toBeChecked();

  const copyPage = async () => {
    await problem.bringToFront();
    await problem.locator('#footer').click();
    await problem.keyboard.press('ControlOrMeta+A');
    await problem.keyboard.press('ControlOrMeta+C');
    await page.bringToFront();
    await box.focus();
    await page.keyboard.press('ControlOrMeta+V');
  };
  await copyPage();
  await expect(dialog(page)).toBeHidden();
  await expect(name(page)).toHaveValue('A. Watermelon & Co');
  await expect(fields(page, 1).nth(0)).toHaveValue('8\n1 2');
  await expect(fields(page, 2).nth(0)).toHaveValue('3\n\n  a < b\n7');
  await expect(fields(page, 2).nth(1)).toHaveValue('NO');
  await expect(code(page)).toContainText('return 42');

  await openDialog(page);
  await expect(dialog(page).getByRole('checkbox', { name: 'Keep the code' })).not.toBeChecked();
  await copyPage();
  await expect(dialog(page)).toBeHidden();
  await expect(code(page)).toContainText('bits/stdc++.h');
  page.on('dialog', (asked) => void asked.accept());
  await page.locator('.titlebar').getByRole('button', { name: 'Undo' }).click();
  await expect(code(page)).toContainText('return 42');
});

test('a bookmark from before still works, although it also sends the address', async ({ page }) => {
  const contents = { url: `${CONTEST}/problem/A`, text: 'A. Sum\ntime limit per test\n1 second\nExample\nInput\n1\nOutput\n1\n', samples: [['1 2', '3']] };
  await page.goto(`/#import=${encodeURIComponent(JSON.stringify(contents))}`);
  await expect(name(page)).toHaveValue('A. Sum', { timeout: 60_000 });
  await turnOnPanels(page);
  await expect(fields(page, 1).nth(0)).toHaveValue('1 2');
  await expect(fields(page, 1).nth(1)).toHaveValue('3');
  expect(new URL(page.url()).hash).toBe('');
});

test('a link that holds no problem says so and changes nothing', async ({ page }) => {
  const said = page.waitForEvent('dialog');
  await page.goto('/#import=%7Bbroken');
  const message = await said;
  expect(message.message()).toContain('Skeletal can’t read it');
  await message.accept();
  await expect(name(page)).toHaveValue('');
  expect(new URL(page.url()).hash).toBe('');
});
