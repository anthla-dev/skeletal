import { expect } from '@playwright/test';
import { editorTab, expectNoProblems, openProblem, pasteCode, runAll, test, verdicts } from './support';

const GEN = `#include <bits/stdc++.h>
int main(int argc, char** argv) {
    std::mt19937 rng(atoi(argv[1]));
    int n = rng() % 4 + 1;
    std::cout << n << '\\n';
    for (int i = 0; i < n; i++) std::cout << (int)(rng() % 2000000000) << ' ';
    std::cout << '\\n';
}
`;

const BRUTE = `#include <bits/stdc++.h>
int main() { int n; std::cin >> n; long long s = 0; for (int i = 0; i < n; i++) { long long x; std::cin >> x; s += x; } std::cout << s << '\\n'; }
`;

const OVERFLOWS = `#include <bits/stdc++.h>
int main() { int n; std::cin >> n; int s = 0; for (int i = 0; i < n; i++) { int x; std::cin >> x; s += x; } std::cout << s << '\\n'; }
`;

const INTERACTOR = `#include <bits/stdc++.h>
using namespace std;
int main() {
    ifstream in("input.txt");
    int secret;
    in >> secret;
    string op;
    int x;
    while (cin >> op >> x) {
        if (op == "!") { cerr << (x == secret ? "ok" : "wrong"); return x == secret ? 0 : 1; }
        cout << (x < secret ? ">" : x > secret ? "<" : "=") << endl;
    }
    return 2;
}
`;

const GUESSER = `#include <bits/stdc++.h>
using namespace std;
int main() {
    int lo = 1, hi = 100;
    while (lo < hi) {
        int mid = (lo + hi) / 2;
        cout << "? " << mid << endl;
        string r;
        cin >> r;
        if (r == "=") { lo = hi = mid; break; }
        if (r == ">") lo = mid + 1; else hi = mid - 1;
    }
    cout << "! " << lo << endl;
}
`;

test('stress testing finds the input that breaks main.cpp and adds it as a case', async ({ page }) => {
  await openProblem(page, { source: OVERFLOWS, tests: [{ input: '1\n5', expected: '5' }], files: { 'gen.cpp': GEN, 'brute.cpp': BRUTE } });
  await page.getByRole('button', { name: 'Stress test' }).click();
  await expect(page.getByRole('status').filter({ hasText: /^Stress run \d+: Wrong answer/ })).toBeVisible({ timeout: 240_000 });
  await expect(page.getByRole('region', { name: 'Case 2' })).toBeVisible();
  await expect(page.locator('.run.stop')).toHaveCount(0, { timeout: 60_000 });
  expect(await verdicts(page)).toEqual(['Wrong answer']);
});

test('stress testing makes gen.cpp and brute.cpp, and says when one is still empty', async ({ page }) => {
  await openProblem(page, { source: '#include <iostream>\nint main() { int n; std::cin >> n; }', tests: [{ input: '1\n5', expected: '5' }] });
  const status = page.locator('.stress-status');
  await page.getByRole('button', { name: 'Stress test' }).click();
  await expect(status).toContainText('Made gen.cpp and brute.cpp.');
  await expect(editorTab(page, 'gen.cpp')).toHaveAttribute('aria-selected', 'true');
  await expect(page.locator('.editor .view-lines')).toContainText('mt19937 rng(atoi(argv[1]));');
  await page.getByRole('button', { name: 'Stress test' }).click();
  await expect(status).toContainText('brute.cpp printed nothing (run 1)', { timeout: 240_000 });
  await pasteCode(page, 'int main() {}');
  await page.getByRole('button', { name: 'Stress test' }).click();
  await expect(status).toContainText('gen.cpp printed nothing (run 1)', { timeout: 240_000 });
});

test('Settings makes the interactor that a problem needs', async ({ page }) => {
  await openProblem(page, { source: GUESSER, checker: 'interactive', tests: [{ input: '42' }] });
  await runAll(page);
  await expect(page.getByText('needs a file named interactor.cpp; Settings can make one')).toBeVisible();
  await page.getByRole('button', { name: 'Settings' }).click();
  await page.getByRole('button', { name: 'Make interactor.cpp from an example' }).click();
  await expect(page.getByRole('dialog', { name: 'Settings' })).toBeHidden();
  await expect(editorTab(page, 'interactor.cpp')).toHaveAttribute('aria-selected', 'true');
  await page.getByRole('button', { name: 'Settings' }).click();
  await expect(page.getByRole('button', { name: /^Make/ })).toHaveCount(0);
});

test('judges an interactive problem with interactor.cpp, and shows what both programs said', async ({ page }) => {
  await openProblem(page, {
    source: GUESSER,
    checker: 'interactive',
    tests: [{ input: '75' }, { input: '100' }, { input: '101' }],
    files: { 'interactor.cpp': INTERACTOR },
  });
  await expect(page.getByRole('region', { name: 'Case 1' })).toContainText('Input, for the interactor as input.txt');
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted', 'Accepted', 'Wrong answer']);
  const rowsOf = (number: number) => page.getByRole('region', { name: `Case ${number}`, exact: true }).getByRole('group', { name: 'Transcript' }).getByRole('row');
  await expect(rowsOf(3)).toHaveText(['Your programInteractor', '? 50>', '? 75>', '? 88>', '? 94>', '? 97>', '? 99>', '! 100']);
  await expect(rowsOf(1)).toHaveCount(0);
  await page.getByRole('region', { name: 'Case 1' }).getByText('Transcript 5 messages').click();
  await expect(rowsOf(1)).toHaveText(['Your programInteractor', '? 50>', '? 75=', '! 75']);
  await expectNoProblems(page, 'with two transcripts open');
});

test('two tabs hold two problems', async ({ page, context }) => {
  await openProblem(page, { source: BRUTE, tests: [{ input: '1\n5', expected: '5' }] });
  const other = await context.newPage();
  await openProblem(other, { source: OVERFLOWS, tests: [{ input: '2\n5 6', expected: '11' }] });
  await runAll(other);
  expect(await verdicts(other)).toEqual(['Accepted']);
  await expect(page.getByRole('region', { name: 'Case 1' }).getByRole('textbox').first()).toHaveValue('1\n5');
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted']);
});

test('a checker with testlib.h accepts any right answer, and shows why it rejects one', async ({ page }) => {
  const checker = `#include "testlib.h"
int main(int argc, char* argv[]) {
    registerTestlibCmd(argc, argv);
    int n = inf.readInt(), a = ouf.readInt(), b = ouf.readInt();
    if (n == 99) quitf(_fail, "no such case");
    if (a + b != n) quitf(_wa, "%d + %d is not %d", a, b, n);
    quitf(_ok, "right");
}
`;
  await openProblem(page, {
    source: '#include <bits/stdc++.h>\nint main() { int n; std::cin >> n; std::cout << n / 2 << " " << n / 2; }\n',
    checker: 'custom',
    tests: [{ input: '10' }, { input: '7' }, { input: '99' }],
    files: { 'checker.cpp': checker },
  });
  await expect(page.getByRole('region', { name: 'Case 1' })).toContainText('Answer, for the checker as answer.txt');
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted', 'Wrong answer', 'Judge error']);
  await expect(page.getByRole('region', { name: 'Case 2' })).toContainText('wrong answer 3 + 3 is not 7');
  await expect(page.getByRole('region', { name: 'Case 3' })).toContainText('FAIL no such case');
});
