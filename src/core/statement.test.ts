import { describe, expect, it } from 'vitest';
import { readStatement } from '../engine/statement';
import { LIMITS } from './limits';
import { freshProblem } from './problem';
import { toProblem } from './statement';

const STATEMENT = readStatement('C. Test\ntime limit per test\n2 seconds\nmemory limit per test\n256 megabytes\ninput\nstandard input\noutput\nstandard output\nExample\nInput\n1\nOutput\n2\n')!;

describe('a problem made from a statement', () => {
  const base = { ...freshProblem('int main() {}\n'), std: 'c++20' as const };
  const make = (patch: object) => toProblem({ ...STATEMENT, ...patch }, base);

  it('takes what the statement says and keeps the rest', () => {
    const { problem, notes } = make({ checker: 'float', eps: 1e-4 });
    expect(problem).toEqual({
      ...base, name: 'C. Test', timeLimitMs: 2000, memoryLimitMb: 256, checker: 'float', eps: 1e-4,
      tests: [{ id: expect.any(String), input: '1', expected: '2' }],
    });
    expect(notes).toEqual([]);
    expect(make({ timeLimitMs: null, memoryLimitMb: null }).problem).toMatchObject({ timeLimitMs: base.timeLimitMs, memoryLimitMb: base.memoryLimitMb, checker: 'tokens' });
  });

  it('holds everything to the same limits as typing, and says what it changed', () => {
    const { problem, notes } = make({
      name: 'x'.repeat(LIMITS.nameChars + 5), timeLimitMs: 15_000, memoryLimitMb: 2048, samples: Array.from({ length: 25 }, () => ({ input: 'y'.repeat(LIMITS.caseChars + 1), expected: '' })),
    });
    expect([problem.name.length, problem.timeLimitMs, problem.memoryLimitMb, problem.tests.length, problem.tests[0]?.input.length])
      .toEqual([LIMITS.nameChars, 10_000, 1024, LIMITS.maxCases, LIMITS.caseChars]);
    expect(notes).toEqual([
      'The time limit is 15 s there and 10 s here, because Skeletal allows 0.1 s to 10 s.',
      'The memory limit is 2048 MB there and 1024 MB here, because Skeletal allows 16 to 1024 MB.',
      'Only the first 20 of its 25 samples fit.',
      'A sample was too long, so its end is missing.',
    ]);
  });

  it('warns about what works differently here', () => {
    const files = readStatement('A. Files\ntime limit per test\n1 second\nmemory limit per test\n256 megabytes\ninput\ninput.txt\noutput\noutput.txt\nCopy data.txt twice.\n')!;
    expect(toProblem(files, base).notes).toEqual([
      'There, programs use input.txt and output.txt. Here they read standard input and write standard output.',
      'It has no samples, so there is one empty case.',
    ]);
    expect(toProblem(files, base).problem.tests).toEqual(base.tests);
    expect(make({ checker: 'interactive' }).notes).toEqual(['It is interactive, so Run needs your own interactor.cpp. Settings can make one to start from, below Compare output.']);
    expect(toProblem({ ...STATEMENT, checker: 'interactive' }, { ...base, files: { 'interactor.cpp': '' } }).notes).toEqual([]);
  });
});
