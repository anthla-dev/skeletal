import { expect, type Page } from '@playwright/test';
import { fakeGcc, openProblem, pasteCode, runAll, test, verdicts } from './support';

const SOURCE = '#include "lib.h"\nint main() { return answer(); }\n';
const FILES = { 'lib.h': '#include <cstdio>\ninline int answer() { return printf("4") - 1; }\n', in1: 'mine\n' };

const card = (page: Page, number: number) => page.getByRole('region', { name: `Case ${number}`, exact: true });
const opinion = (page: Page, number: number) => card(page, number).getByRole('group', { name: 'GCC 14.2 on Compiler Explorer' });

test('sends one case to GCC when asked, shows its verdict, and forgets it once the code changes', async ({ page }) => {
  const asked = await fakeGcc(page, (stdin) => ({ stdout: [{ text: stdin.trim() === '2' ? '5' : '4' }] }));
  await openProblem(page, { source: SOURCE, tests: [{ input: '1\n', expected: '4' }, { input: '2\n', expected: '4' }], files: FILES });
  await expect(page.getByRole('button', { name: /Check with GCC/ })).toHaveCount(0);
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted', 'Accepted']);
  expect(asked).toEqual([]);

  await opinion(page, 2).getByRole('button', { name: 'Check with GCC 14.2' }).click();
  await expect(opinion(page, 2).locator('.badge')).toHaveText('Wrong answer');
  await expect(opinion(page, 2)).toContainText('15 ms');
  await expect(opinion(page, 2)).toContainText('1st token differs');
  expect(asked).toMatchObject([{
    url: 'https://godbolt.org/api/compiler/g142/compile',
    body: { source: SOURCE, files: [{ filename: 'lib.h' }], options: { userArguments: '-std=c++23 -O2 -DONLINE_JUDGE', executeParameters: { stdin: '2\n' } } },
  }]);
  expect(await verdicts(page)).toEqual(['Accepted', 'Accepted']);
  await opinion(page, 1).getByRole('button', { name: 'Check with GCC 14.2' }).click();
  await expect(opinion(page, 1).locator('.badge')).toHaveText('Accepted');

  await pasteCode(page, `${SOURCE}\n// changed\n`);
  await expect(card(page, 1).getByRole('button', { name: 'Check with GCC 14.2' })).toBeVisible();
  await expect(opinion(page, 2).locator('.badge')).toHaveCount(0);
});

test('doesn’t fail a program for the smaller machine it gets there', async ({ page }) => {
  await fakeGcc(page, (stdin) => (stdin.trim() === '1' ? { stdout: [{ text: '4' }], execTime: '3080' } : { code: 137 }));
  await openProblem(page, { source: SOURCE, tests: [{ input: '1\n', expected: '4' }, { input: '2\n', expected: '4' }], files: FILES });
  await runAll(page);
  await opinion(page, 1).getByRole('button', { name: 'Check with GCC 14.2' }).click();
  await expect(opinion(page, 1).locator('.badge')).toHaveText('Accepted, but slow');
  await expect(opinion(page, 1).locator('.reason')).toHaveText('took 3080 ms there, over the time limit of 2000 ms; programs get half a processor core there, so it may still be fast enough');
  await opinion(page, 2).getByRole('button', { name: 'Check with GCC 14.2' }).click();
  await expect(opinion(page, 2).locator('.badge')).toHaveText('Judge error');
  await expect(opinion(page, 2).locator('.reason')).toContainText('only 200 MB of memory');
});

test('shows what g++ says about code that it can’t compile, and has no button for an interactive problem', async ({ page }) => {
  await fakeGcc(page, () => ({ code: -1, didExecute: false, buildResult: { code: 1, stdout: [], stderr: [{ text: '<source>:2:28: error: no such thing' }] } }));
  await openProblem(page, { source: 'int main() { return missing; }\n', tests: [{ input: '' }] });
  await runAll(page);
  await opinion(page, 1).getByRole('button', { name: 'Check with GCC 14.2' }).click();
  await expect(opinion(page, 1).locator('.badge')).toHaveText('Compilation error');
  await expect(opinion(page, 1).locator('.reason')).toHaveText('main.cpp:2:28: error: no such thing');
  await page.getByRole('button', { name: 'Settings' }).click();
  await page.getByLabel('Compare output').selectOption('interactive');
  await page.getByRole('button', { name: 'Done' }).click();
  await expect(page.getByRole('button', { name: /Check with GCC/ })).toHaveCount(0);
});
