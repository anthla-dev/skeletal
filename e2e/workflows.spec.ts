import { expect } from '@playwright/test';
import { openProblem, runAll, test, verdicts } from './support';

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
  await openProblem(page, { source: OVERFLOWS, tests: [{ id: 'a', input: '1\n5', expected: '5' }], files: { 'gen.cpp': GEN, 'brute.cpp': BRUTE } });
  await page.getByRole('button', { name: 'Stress test' }).click();
  await expect(page.getByRole('status').filter({ hasText: /^Stress run \d+: Wrong answer/ })).toBeVisible({ timeout: 240_000 });
  await expect(page.getByRole('region', { name: 'Case 2' })).toBeVisible();
  await expect(page.locator('.run.stop')).toHaveCount(0, { timeout: 60_000 });
  expect(await verdicts(page)).toEqual(['Wrong answer']);
});

test('stress testing waits for gen.cpp and brute.cpp', async ({ page }) => {
  await openProblem(page, { source: OVERFLOWS, tests: [{ id: 'a', input: '1\n5', expected: '5' }] });
  const button = page.getByRole('button', { name: 'Stress test' });
  await expect(button).toBeDisabled();
  await expect(button).toHaveAttribute('title', /Add gen\.cpp and brute\.cpp/);
});

test('judges an interactive problem with interactor.cpp', async ({ page }) => {
  await openProblem(page, {
    source: GUESSER,
    checker: 'interactive',
    tests: [{ id: 'a', input: '37', expected: null }, { id: 'b', input: '100', expected: null }],
    files: { 'interactor.cpp': INTERACTOR },
  });
  await expect(page.getByRole('region', { name: 'Case 1' })).toContainText('Input, for the interactor as input.txt');
  await runAll(page);
  expect(await verdicts(page)).toEqual(['Accepted', 'Accepted']);
});

test('only one tab saves, and another can take over', async ({ page, context }) => {
  await openProblem(page, { source: BRUTE, tests: [{ id: 'a', input: '1\n5', expected: '5' }] });
  await expect(page.locator('.save-warning')).toHaveCount(0);
  const other = await context.newPage();
  await other.goto('/');
  await expect(other.locator('.save-warning')).toHaveText(/open in another tab/);
  await other.getByRole('button', { name: 'Use this tab' }).click();
  await expect(other.locator('.save-warning')).toHaveCount(0);
  await expect(page.locator('.save-warning')).toHaveText(/open in another tab/);
  await expect(page.getByRole('button', { name: 'Use this tab' })).toBeVisible();
});
