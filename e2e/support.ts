import { readFileSync } from 'node:fs';
import { expect, test as base, type Page } from '@playwright/test';
import type { Checker } from '../src/core/problem';

interface TestProblem {
  source: string;
  tests: { input: string; expected?: string }[];
  timeLimitMs?: number;
  checker?: Checker;
  files?: Record<string, string>;
}

interface Axe {
  run: () => Promise<{ violations: { id: string; help: string; nodes: { target: string[]; failureSummary: string }[] }[] }>;
}

export const siteHeaders = (): Record<string, string> => JSON.parse(readFileSync('target/site/made.json', 'utf8')).headers;

const AXE = readFileSync('node_modules/axe-core/axe.min.js', 'utf8');

interface GccRequest {
  source: string;
  files: { filename: string }[];
  options: { userArguments: string; executeParameters: { stdin: string } };
}

export const test = base.extend<{ policyHolds: void }>({
  policyHolds: [async ({ page }, runTest) => {
    const blocked: string[] = [];
    page.on('console', (message) => {
      if (/Content.Security.Policy/.test(message.text())) blocked.push(message.text());
    });
    await runTest();
    expect(blocked, 'the page broke its own Content-Security-Policy').toEqual([]);
  }, { auto: true }],
});

export const TO_THE_END = process.platform === 'darwin' ? 'Meta+ArrowDown' : 'Control+End';

export const editorTab = (page: Page, name: string) =>
  page.getByRole('tablist', { name: 'Open files' }).getByRole('tab').filter({ has: page.getByText(name, { exact: true }) });

export async function copyText(page: Page, text: string) {
  await page.evaluate((value) => {
    const field = document.body.appendChild(document.createElement('textarea'));
    field.value = 'copied';
    field.select();
    document.addEventListener('copy', (event) => {
      event.clipboardData?.setData('text/plain', value);
      event.preventDefault();
      field.remove();
    }, { once: true });
  }, text);
  await page.keyboard.press('ControlOrMeta+C');
}

export async function pasteCode(page: Page, code: string) {
  await copyText(page, code);
  await page.locator('.editor .monaco-editor textarea').first().focus();
  await page.keyboard.press('ControlOrMeta+A');
  await page.keyboard.press('Delete');
  await expect(page.locator('.editor .view-lines')).toHaveText('');
  await page.keyboard.press('ControlOrMeta+V');
  await expect(page.locator('.editor .view-lines')).toContainText(code.trim().split('\n').at(-1) ?? '');
}

async function addFile(page: Page, name: string, text: string) {
  const tabs = page.getByRole('tablist', { name: 'Open files' });
  await page.locator('.editor-tabs').getByRole('button', { name: 'New file' }).click();
  await pasteCode(page, text);
  const made = tabs.getByRole('tab', { selected: true });
  if ((await made.locator('.tab-name').textContent()) === name) return;
  await made.dblclick();
  await tabs.getByRole('textbox').fill(name);
  await tabs.getByRole('textbox').press('Enter');
  await expect(editorTab(page, name)).toHaveAttribute('aria-selected', 'true');
}

export async function openStart(page: Page) {
  page.on('filechooser', () => {});
  await page.goto('/');
  await expect(page.locator('.monaco-editor .view-lines').first()).toBeVisible({ timeout: 60_000 });
}

export async function turnOnPanels(page: Page) {
  await page.getByRole('button', { name: 'Settings' }).click();
  for (const name of [/^Explorer/, /^Test cases/, /^Output/]) await page.getByRole('checkbox', { name }).check();
  await page.getByRole('button', { name: 'Done' }).click();
  await page.getByRole('tab', { name: 'Terminal' }).click({ button: 'right' });
  await page.getByRole('menuitem', { name: 'Reset layout' }).click();
}

export async function openEditor(page: Page) {
  await openStart(page);
  await turnOnPanels(page);
}

export async function openProblem(page: Page, problem: TestProblem) {
  await openEditor(page);
  if (problem.checker || problem.timeLimitMs) {
    await page.getByRole('button', { name: 'Settings' }).click();
    if (problem.timeLimitMs) await page.getByLabel('Time limit').fill(String(problem.timeLimitMs));
    if (problem.checker) await page.getByLabel('Compare output').selectOption(problem.checker);
    await page.getByRole('button', { name: 'Done' }).click();
  }
  for (const [i, { input, expected = '' }] of problem.tests.entries()) {
    if (i) await page.getByRole('button', { name: 'Add case' }).click();
    const fields = page.getByRole('region', { name: `Case ${i + 1}`, exact: true }).getByRole('textbox');
    await fields.nth(1).fill(expected);
    await fields.nth(0).fill(input);
  }
  for (const [name, text] of Object.entries(problem.files ?? {})) await addFile(page, name, text);
  await editorTab(page, 'main.cpp').click();
  await pasteCode(page, problem.source);
}

export async function runAll(page: Page, timeout = 240_000) {
  await page.getByRole('button', { name: /Run all cases/ }).click();
  await expect(page.locator('.run.stop')).toHaveCount(0, { timeout });
}

export async function caseTimes(page: Page): Promise<number[]> {
  return page.$$eval('.case .metrics span:first-child', (spans) => spans.map((s) => Number.parseInt(s.textContent ?? '', 10)));
}

export async function verdicts(page: Page): Promise<string[]> {
  return page.$$eval('.case-head .badge', (badges) => badges.map((b) => (b.textContent ?? '').trim()));
}

export async function expectNoProblems(page: Page, state: string) {
  await page.evaluate(AXE);
  const problems = await page.evaluate(async () => {
    const { violations } = await (window as unknown as { axe: Axe }).axe.run();
    return violations.flatMap(({ id, help, nodes }) => nodes.map(({ target, failureSummary }) => `${id}: ${help}\n${target.join(' ')}\n${failureSummary}`));
  });
  expect(problems, state).toEqual([]);
}

export async function fakeGcc(page: Page, answer: (stdin: string) => object | null) {
  const asked: { url: string; body: GccRequest }[] = [];
  await page.route('https://godbolt.org/**', async (route) => {
    const body = route.request().postDataJSON() as GccRequest;
    asked.push({ url: route.request().url(), body });
    const said = answer(body.options.executeParameters.stdin);
    if (!said) return;
    await route.fulfill({
      status: 200,
      contentType: 'application/json',
      headers: { 'access-control-allow-origin': '*' },
      body: JSON.stringify({ code: 0, didExecute: true, stdout: [], stderr: [], execTime: '15', buildResult: { code: 0, stdout: [], stderr: [] }, ...said }),
    });
  });
  return asked;
}
