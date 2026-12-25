import { BRUTE, GENERATOR, SOURCE } from '../../core/files';
import { formatBytes } from '../../core/format';
import { LIMITS } from '../../core/limits';
import { StressDiagram } from './diagrams';
import { Cpp } from './parts';

const GENERATOR_CODE = `#include <bits/stdc++.h>
using namespace std;

int main(int, char** argv) {
    mt19937 rng(atoi(argv[1]));
    int n = rng() % 6 + 1;
    cout << n << "\\n";
    for (int i = 0; i < n; i++) cout << rng() % 10 << " ";
    cout << "\\n";
}
`;

export function Stress() {
  return (
    <>
      <p>
        When your code passes the samples but fails on Codeforces, a stress test can find a small input that breaks it.
        You write a program that makes random inputs, and a slow solution that you trust.
      </p>
      <StressDiagram />
      <ol className="docs-steps">
        <li>
          <b>Add {GENERATOR}</b>, which prints a random input. Type <code>code {GENERATOR}</code> in the terminal, or
          press <b>+</b> beside the editor tabs and double-click the new tab to rename it.
        </li>
        <li><b>Add {BRUTE}</b> the same way. It solves the problem slowly but surely.</li>
        <li>
          <b>Press Stress test.</b> It stops when {SOURCE} crashes, runs out of time or gives a different answer, or
          after {LIMITS.stressRuns.toLocaleString('en-US')} rounds or {LIMITS.stressBudgetMs / 1000} seconds.
        </li>
      </ol>
      <p>The input that broke {SOURCE} becomes a new case, with the answer from {BRUTE} as its expected output, and runs straight away.</p>
      <Cpp name={GENERATOR} code={GENERATOR_CODE} />
      <p>
        {GENERATOR} gets the round number as <code>argv[1]</code>. Use it as the seed, as above, or every round gets the same input.
        Keep inputs small: a short one is easier to follow by hand, and {formatBytes(LIMITS.stressInputBytes)} is the most it can print.
      </p>
      <p>
        If a problem has many right answers, add a <a href="#checkers">checker</a>, or every round that finds another one counts as wrong.
      </p>
      <p>If there is no room for another case, the input goes in a file named <code>stress-in</code>.</p>
    </>
  );
}
