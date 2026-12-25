import { describe, expect, it } from 'vitest';
import { LIMITS } from './limits';
import { freshProblem, type Problem } from './problem';
import { problemFileName, readProblem, tooBigToSave, writeProblem } from './problem-file';

const fresh = freshProblem('int main() {}\n');

const problem: Problem = {
  name: 'B. Two “Arrays”',
  url: 'https://codeforces.com/contest/1234/problem/B',
  std: 'c++20',
  timeLimitMs: 1500,
  memoryLimitMb: 512,
  checker: 'float',
  eps: 1e-9,
  source: '#include <cstdio>\nint main() { puts("\\u2264 ≤ 😀\t"); }\n',
  tests: [
    { id: 'a', input: '3\n1 2 3\n', expected: '6\n' },
    { id: 'b', input: '', expected: null },
    { id: 'c', input: ' \\ "quoted" \u0001 \uD800', expected: '' },
  ],
  files: { in1: '5\n1 2 3 4 5\n', 'gen.cpp': 'int main() {}', 'constructor': 'x', '7': 'seven' },
};

const saved = (patch: object) => JSON.stringify({ kind: 'skeletal-problem', version: 1, ...patch });

const withoutIds = (p: Problem) => ({ ...p, tests: p.tests.map(({ input, expected }) => ({ input, expected })) });

function opened(contents: string) {
  const result = readProblem(contents, fresh);
  if ('error' in result) throw new Error(result.error);
  return result;
}

describe('a problem file', () => {
  it('brings back exactly what was saved, in plain JSON', () => {
    const contents = writeProblem(problem).join('');
    const { problem: back, leftOut } = opened(contents);
    expect(withoutIds(back)).toEqual(withoutIds(problem));
    expect(leftOut).toBeNull();
    expect(new Set(back.tests.map((t) => t.id)).size).toBe(3);
    expect(JSON.parse(contents)).toMatchObject({ kind: 'skeletal-problem', version: 1, name: 'B. Two “Arrays”', timeLimitMs: 1500 });
    expect(contents.split('\n').slice(0, 5)).toEqual(['{', '  "kind": "skeletal-problem",', '  "version": 1,', '  "name": "B. Two “Arrays”",', '  "url": "https://codeforces.com/contest/1234/problem/B",']);
  });

  it('keeps a problem with no cases, files or name readable', () => {
    const { problem: back } = opened(writeProblem({ ...fresh, tests: [], files: {} }).join(''));
    expect(withoutIds(back)).toEqual(withoutIds(fresh));
  });

  it('keeps an address only if it leads to Codeforces', () => {
    const url = (address: unknown) => opened(saved({ url: address })).problem.url;
    expect(url('https://codeforces.com/gym/102/problem/A?mobile=true')).toBe('https://codeforces.com/gym/102/problem/A');
    for (const address of ['javascript:alert(1)', 'https://codeforces.com.example.org/contest/1/problem/A', 'http://codeforces.com/contest/1/problem/A', 7, null, undefined]) {
      expect(url(address)).toBeNull();
    }
  });

  it('is named after the problem', () => {
    expect(problemFileName('A. Two Buttons')).toBe('A_Two_Buttons.skeletal.json');
    expect(problemFileName('  ')).toBe('Untitled-problem.skeletal.json');
  });

  it('is refused when it isn’t one, is damaged, or comes from a newer version', () => {
    const refused = (contents: string) => readProblem(contents, fresh);
    for (const contents of ['', 'int main() {}', '{"kind":"skeletal-problem","version":1,"source":"cut of', '[]', 'null', '{}', '{"kind":"other","version":1}']) {
      expect(refused(contents)).toEqual({ error: expect.stringContaining('isn’t a problem saved with Download problem') });
    }
    expect(refused('{"kind":"skeletal-problem"}')).toEqual({ error: expect.stringContaining('damaged') });
    expect(refused(saved({ version: 2 }))).toEqual({ error: expect.stringContaining('newer version of Skeletal') });
  });

  it('opens after an editor added a byte order mark or Windows line endings', () => {
    const contents = `\uFEFF${saved({ source: 'a\r\nb', tests: [{ input: '1\r\n2', expected: '3\r\n' }], files: { in1: '4\r\n5' } })}`;
    const { problem: back, leftOut } = opened(contents);
    expect([back.source, back.tests[0]?.input, back.tests[0]?.expected, back.files.in1]).toEqual(['a\nb', '1\n2', '3\n', '4\n5']);
    expect(leftOut).toBeNull();
  });

  it('fills in what is missing with the defaults', () => {
    const { problem: back, leftOut } = opened(saved({ name: 'Only a name' }));
    expect(withoutIds(back)).toEqual(withoutIds({ ...fresh, name: 'Only a name' }));
    expect(leftOut).toBeNull();
  });

  it('holds everything to the same limits as typing, and says what was left out', () => {
    const { problem: back, leftOut } = opened(saved({
      name: 7,
      timeLimitMs: 60_000,
      memoryLimitMb: 'much',
      checker: 'toString',
      std: 'c++98',
      eps: -1,
      tests: [...Array.from({ length: 22 }, (_, i) => ({ input: String(i), expected: '' })), 'text', { input: 5 }],
      files: { '../etc/passwd': 'x', in1: 7, ok: 'fine' },
    }));
    expect(back).toMatchObject({ name: '', timeLimitMs: 10_000, memoryLimitMb: 256, checker: 'tokens', std: 'c++23', eps: 0, files: { ok: 'fine' } });
    expect(back.tests).toHaveLength(LIMITS.maxCases);
    expect(leftOut).toBe('4 cases, 2 files, settings with values that aren’t allowed');
  });

  it('never lets a file name reach the object’s prototype', () => {
    const { problem: back, leftOut } = opened('{"kind":"skeletal-problem","version":1,"files":{"__proto__":"x","in1":"1"}}');
    expect(Object.keys(back.files)).toEqual(['in1']);
    expect(Object.getPrototypeOf(back.files)).toBe(Object.prototype);
    expect(leftOut).toBe('1 file');
  });

  it('cuts texts that are too long, one at a time and in all', () => {
    const full = 'x'.repeat(LIMITS.fileChars);
    const files = Object.fromEntries(Array.from({ length: 10 }, (_, i) => [`f${i}`, full]));
    const { problem: back, leftOut } = opened(saved({ tests: [{ input: `${'1'.repeat(LIMITS.caseChars)}22`, expected: null }], files }));
    expect(back.tests[0]?.input).toBe('1'.repeat(LIMITS.caseChars));
    expect(Object.values(back.files).reduce((n, text) => n + text.length, 0)).toBe(LIMITS.totalFileChars);
    expect(leftOut).toBe('the end of 3 texts over the size limit');
  });

  it('is turned down before it is saved if it would be too big to open', () => {
    expect(tooBigToSave(LIMITS.problemFileBytes)).toBeNull();
    expect(tooBigToSave(LIMITS.problemFileBytes + 1)).toContain('a problem file can hold 256 MB');
  });
});
