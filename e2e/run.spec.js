import { readFileSync } from 'node:fs';
import { expect } from '@playwright/test';
import { openEditor, openProblem, runAll, test, turnOnPanels, verdicts } from './support.js';

const SUM = `#include <bits/stdc++.h>
using namespace std;
int main() {
    long long a, b;
    cin >> a >> b;
    cout << a + b << '\\n';
}
`;

test('runs every case and shows each verdict, with the diff of a wrong answer', async ({ page }) => {
  await openProblem(page, { source: SUM, tests: [{ input: '1 2', expected: '3' }, { input: '5 5', expected: '11' }] });
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted', 'Wrong answer']);
  const wrong = page.getByRole('region', { name: 'Case 2' });
  await expect(wrong).toContainText('11');
  await expect(wrong).toContainText('10');
});

test('says when an accepted case was over the time limit, everywhere the result shows', async ({ page }) => {
  await openProblem(page, {
    source: `#include <bits/stdc++.h>
int main() { int ms; std::cin >> ms; auto end = std::chrono::steady_clock::now() + std::chrono::milliseconds(ms); while (std::chrono::steady_clock::now() < end); std::cout << ms; }
`,
    timeLimitMs: 500,
    tests: [{ input: '1', expected: '1' }, { input: '700', expected: '700' }],
  });
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted', 'Accepted, but slow']);
  await expect(page.getByRole('region', { name: 'Case 2' })).toContainText(/took 7\d\d ms, over the time limit of 500 ms/);
  await expect(page.getByRole('heading', { name: 'Accepted, but slow' })).toBeVisible();
  await expect(page.locator('.strip')).toContainText(/2 of 2 accepted.*over the time\slimit/);
});

test('names each kind of crash and its line, in every browser’s words', async ({ page, browserName }) => {
  await openProblem(page, {
    source: `#include <bits/stdc++.h>
using namespace std;
char *volatile sink;
int deep(int d) { char big[65536]; sink = big; big[0] = (char)d; return deep(d + 1) + sink[1]; }
int main() {
  int kind;
  cin >> kind;
  volatile int zero = 0, lowest = INT_MIN;
  int* volatile nowhere = nullptr;
  if (kind == 0) cout << 7 / zero;
  if (kind == 1) cout << lowest / (zero - 1);
  if (kind == 2) *nowhere = kind;
  if (kind == 3) assert(zero);
  if (kind == 4) cout << deep(0);
  if (kind == 5) return 3;
}`,
    tests: ['0', '1', '2', '3', '4', '5'].map((input) => ({ input })),
  });
  await runAll(page);
  const main = browserName === 'webkit' ? 'It stopped in the function at line 5.' : null;
  const deep = browserName === 'webkit' ? 'It stopped in the function at line 4.' : 'It stopped on line 4.';
  const crashes = [
    ['SIGFPE', main ?? 'It stopped on line 10.'],
    ['SIGFPE', main ?? 'It stopped on line 11.'],
    ['SIGSEGV', main ?? 'It stopped on line 12.'],
    ['SIGABRT', main ?? 'It stopped on line 13.'],
    ['stack overflow', deep],
  ];
  const region = (number) => page.getByRole('region', { name: `Case ${number}`, exact: true });
  for (const [i, [reason, place]] of crashes.entries()) {
    await expect(region(i + 1).locator('.reason')).toContainText(reason);
    await expect(region(i + 1).locator('.places')).toHaveText(place);
  }
  await expect(region(6).locator('.reason')).toContainText('exit code 3');
  await expect(region(6).locator('.places')).toHaveCount(0);

  await region(5).getByRole('button', { name: 'line 4' }).click();
  await expect(page.locator('.editor .active-line-number')).toHaveText('4');
  await expect(page.locator('.editor .monaco-editor').first()).toHaveClass(/focused/);
});

test('says which line of a slow program took the time, and Safari in which function', async ({ page, browserName }) => {
  await openProblem(page, {
    source: `#include <bits/stdc++.h>
using namespace std;
int main() {
  long long n, sum = 0;
  cin >> n;
  for (long long i = 0; i < n; i++)
    sum = (sum * 31 + i) % (i + 7);
  cout << sum;
}`,
    timeLimitMs: 300,
    tests: [{ input: '1000000000000' }],
  });
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Time limit exceeded']);
  const place = browserName === 'webkit' ? 'the function at line 3' : 'line 7';
  await expect(page.locator('.places')).toHaveText(`Most of the time went to ${place}.`);
});

test('marks a compile error in the editor and shows the compiler’s message', async ({ page }) => {
  await openProblem(page, { source: 'int main() {\n    return undefined_name;\n}\n', tests: [{ input: '' }] });
  await runAll(page);
  await expect(page.locator('.monaco-editor .squiggly-error').first()).toBeVisible();
  await expect(page.getByRole('tabpanel').filter({ hasText: 'undefined_name' }).first()).toBeVisible();
});

test('downloads the code as it is in the editor, without asking anything', async ({ page }) => {
  const asked = [];
  page.on('dialog', (dialog) => {
    asked.push(dialog.type());
    void dialog.accept();
  });
  await openProblem(page, { source: SUM, tests: [{ input: '1 2', expected: '3' }] });
  await page.getByLabel('Problem name').fill('A. Sum');
  const [download] = await Promise.all([page.waitForEvent('download'), page.getByRole('button', { name: 'Download .cpp' }).click()]);
  expect(download.suggestedFilename()).toBe('A_Sum.cpp');
  expect(readFileSync(await download.path(), 'utf8')).toBe(SUM);
  expect(asked).toEqual([]);
});

test('asks before a reload when there is work to lose, and then starts over', async ({ page }) => {
  await openProblem(page, { source: SUM, tests: [{ input: '1 2', expected: '3' }] });
  await page.getByRole('button', { name: 'Settings' }).click();
  await page.getByLabel('Font size').fill('20');
  await page.getByRole('button', { name: 'Done' }).click();

  const asked = [];
  page.on('dialog', (dialog) => {
    asked.push(dialog.type());
    void dialog.accept();
  });
  await page.reload();
  expect(asked).toEqual(['beforeunload']);
  await turnOnPanels(page);
  const input = page.getByRole('region', { name: 'Case 1' }).getByRole('textbox').first();
  await expect(input).toHaveValue('');
  await expect(page.locator('.editor .view-lines')).toContainText('return 0;');
  await page.getByRole('button', { name: 'Settings' }).click();
  await expect(page.getByLabel('Font size')).not.toHaveValue('20');

  await page.reload();
  expect(asked).toHaveLength(1);
});

test('reads keys through a text box, so that Chrome won’t unload an idle tab with code in it', async ({ page }) => {
  await openEditor(page);
  await page.locator('.editor .view-lines').click();
  expect(await page.evaluate(() => document.activeElement?.tagName)).toBe('TEXTAREA');
});

test('stores nothing, and deletes what earlier versions stored', async ({ page }) => {
  const stored = () => page.evaluate(async () => ({ local: localStorage.length, session: sessionStorage.length, databases: (await indexedDB.databases()).length }));
  await page.goto('/docs');
  await page.evaluate(() => new Promise((resolve, reject) => {
    localStorage.setItem('skeletal.settings', '{"tabSize":2}');
    const request = indexedDB.open('skeletal-workspace', 1);
    request.onsuccess = () => {
      request.result.close();
      resolve();
    };
    request.onerror = () => reject(request.error);
  }));
  expect(await stored()).toEqual({ local: 1, session: 0, databases: 1 });
  await openProblem(page, { source: SUM, tests: [{ input: '1 2', expected: '3' }], files: { in1: '40 2\n' } });
  await runAll(page);
  await page.locator('.xterm').click();
  await page.keyboard.type('echo 5 > in2');
  await page.keyboard.press('Enter');
  await page.waitForTimeout(1000);
  expect(await stored()).toEqual({ local: 0, session: 0, databases: 0 });
});

test('follows recursion a million calls deep', async ({ page }) => {
  await openProblem(page, {
    source: `#include <bits/stdc++.h>
using namespace std;
int main() {
  int n;
  cin >> n;
  vector<int> next(n, -1);
  for (int i = 0; i + 1 < n; i++) next[i] = i + 1;
  function<long long(int)> walk = [&](int at) { return next[at] < 0 ? 0LL : walk(next[at]) + at; };
  cout << walk(0) << endl;
}`,
    tests: [{ input: '1000', expected: '498501' }, { input: '1000000', expected: '499998500001' }],
  });
  await runAll(page);
  const switchesStacks = await page.evaluate(() => 'promising' in WebAssembly);
  expect(await verdicts(page)).toEqual(['Accepted', switchesStacks ? 'Accepted' : 'Runtime error']);
  if (!switchesStacks) await expect(page.getByRole('region', { name: 'Case 2' })).toContainText('the recursion is too deep for this browser');
});

test('runs a program with exceptions, and names the one that nothing catches', async ({ page }) => {
  await openProblem(page, {
    source: `#include <bits/stdc++.h>
using namespace std;
int seek(const vector<int>& v, int at) { return at < 1000 ? seek(v, at + 1) + v.at(at) : v.at(at); }
int main() {
  int catches;
  cin >> catches;
  try {
    cout << seek({}, 0);
  } catch (const out_of_range&) {
    if (!catches) throw runtime_error("too far");
    cout << "caught" << endl;
  }
}`,
    tests: [{ input: '1', expected: 'caught' }, { input: '0', expected: 'caught' }],
  });
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted', 'Runtime error']);
  await expect(page.getByRole('region', { name: 'Case 2' })).toContainText('uncaught exception of type std::runtime_error: too far');
  await expect(page.locator('.editor').locator('.squiggly-error, .squiggly-warning')).toHaveCount(0);
});

test('starts the compiler with the page once the browser has it, and downloads nothing before that', async ({ page, context }) => {
  const compilers = (p) => p.workers().filter((worker) => worker.url().includes('compile.worker')).length;
  const fetched = [];
  context.on('requestfinished', (request) => {
    if (request.url().includes('/clang/')) fetched.push(request.url());
  });
  await openEditor(page);
  await page.waitForTimeout(3000);
  expect([compilers(page), fetched]).toEqual([0, []]);
  await runAll(page);
  await expect.poll(() => page.evaluate(async () => (await (await caches.open('skeletal-tools')).keys()).map(({ url }) => url)))
    .toContainEqual(expect.stringMatching(/\/clang-[\da-f]+\.wasm$/));

  const later = await context.newPage();
  await openEditor(later);
  await expect.poll(() => compilers(later)).toBe(1);
  await runAll(later);
  expect(await verdicts(later)).toEqual(['Ran without a check']);
});

test('stops a run that never ends', async ({ page }) => {
  await openProblem(page, {
    source: 'int main() { volatile unsigned long long x = 0; for (;;) x++; }\n',
    timeLimitMs: 10_000,
    tests: [{ input: '' }],
  });
  await page.getByRole('button', { name: /Run all cases/ }).click();
  await expect(page.locator('.badge.running')).toBeVisible();
  await page.getByRole('button', { name: 'Stop' }).click();
  await expect(page.locator('.run.stop')).toHaveCount(0);
  expect(await verdicts(page)).toEqual(['Stopped']);
});
