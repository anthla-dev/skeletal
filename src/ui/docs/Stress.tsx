import { BRUTE, GENERATOR, SOURCE } from '../../core/files';
import { count, formatBytes } from '../../core/format';
import { LIMITS } from '../../core/limits';
import { helperTemplate } from '../../core/templates';
import { StressDiagram } from './diagrams';
import { Cpp } from './parts';

export function Stress() {
  return (
    <>
      <p>
        When your code passes the samples but fails on Codeforces, a stress test can find a small input that breaks it.
        You write a program that makes random inputs, and a slow solution that you trust.
      </p>
      <StressDiagram />
      <ol className="docs-steps">
        <li><b>Press Stress test.</b> The first time, this makes {GENERATOR} and {BRUTE} for you.</li>
        <li><b>Change both to fit the problem.</b> {GENERATOR} prints a random input, and {BRUTE} solves the problem slowly but surely.</li>
        <li>
          <b>Press Stress test again.</b> It stops when {SOURCE} crashes, runs out of time or gives a different answer, or
          after {count(LIMITS.stressRuns)} rounds or {LIMITS.stressBudgetMs / 1000} seconds.
        </li>
      </ol>
      <p>The input that broke {SOURCE} becomes a new case, with the answer from {BRUTE} as its expected output, and runs straight away.</p>
      <Cpp name={GENERATOR} code={helperTemplate(GENERATOR, 4)} />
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
