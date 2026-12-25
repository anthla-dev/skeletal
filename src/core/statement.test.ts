import { describe, expect, it } from 'vitest';
import { LIMITS } from './limits';
import { freshProblem } from './problem';
import { readStatement, toProblem } from './statement';

const WATERMELON = `Codeforces

    HOME
    PROBLEMSET

Pay attention: the next round has examples and a time limit.

A. Watermelon
time limit per test
1 second
memory limit per test
64 megabytes
input
standard input
output
standard output

One hot summer day Pete and his friend Billy decided to buy a watermelon.
Input

The first (and the only) input line contains integer number w.
Output

Print YES, if the boys can divide the watermelon into two parts.
Examples
Input
Copy
8
Output
Copy
YES

Input
Copy
5 1

  7
Output
Copy
NO
Note

For example, the boys can divide the watermelon into two parts of 2 and 6 kilos.

Codeforces (c) Copyright 2010-2026 Mike Mirzayanov`;

const RUSSIAN = `B. Простая задача
ограничение по времени на тест2.5 секунды
ограничение по памяти на тест256 мегабайт
вводстандартный ввод
выводстандартный вывод

Вы можете выводить каждую букву в любом регистре.

Входные данные
Первая строка содержит число.

Выходные данные
Выведите ответ.

Пример
Входные данныеСкопировать
1\u00A02
Выходные данныеСкопировать
Да
Codeforces (c) Copyright 2010-2026 Михаил Мирзаянов
Время на сервере: 10:00`;

const statement = (body: string, samples = 'Example\nInput\n1\nOutput\n2\n') =>
  readStatement(`C. Test\ntime limit per test\n2 seconds\nmemory limit per test\n256 megabytes\ninput\nstandard input\noutput\nstandard output\n${body}\n${samples}`)!;

describe('a statement copied from Codeforces', () => {
  it('gives its name, limits and samples, whatever else is on the page', () => {
    expect(readStatement(WATERMELON)).toEqual({
      name: 'A. Watermelon', url: null, timeLimitMs: 1000, memoryLimitMb: 64, checker: null, eps: null, ioFiles: [],
      samples: [{ input: '8', expected: 'YES' }, { input: '5 1\n\n  7', expected: 'NO' }],
    });
    expect(readStatement(WATERMELON.replaceAll('\n', '\r\n'))).toEqual(readStatement(WATERMELON));
  });

  it('can be in Russian, with labels that run into their values', () => {
    expect(readStatement(RUSSIAN)).toMatchObject({
      name: 'B. Простая задача', timeLimitMs: 2500, memoryLimitMb: 256, checker: 'tokens_ci', samples: [{ input: '1 2', expected: 'Да' }],
    });
  });

  it('can be only the examples, or have none', () => {
    expect(readStatement('Example\nInputCopy\n3\nOutputCopy\n4\n')).toMatchObject({ name: '', timeLimitMs: null, samples: [{ input: '3', expected: '4' }] });
    expect(statement('Nothing to read.', '').samples).toEqual([]);
  });

  it('is told apart from any other text', () => {
    for (const text of ['', 'int main() {}', 'Input\n1\nOutput\n2', 'Examples\nare useful', 'x'.repeat(3_000_000), '\n'.repeat(500_000)]) expect(readStatement(text)).toBeNull();
  });

  it('says how to compare the output', () => {
    const compares = (body: string) => {
      const { checker, eps } = statement(body);
      return [checker, eps];
    };
    expect(compares('Print the sum.')).toEqual([null, null]);
    expect(compares('You can print each letter in any case (upper or lower).')).toEqual(['tokens_ci', null]);
    expect(compares('You can output the answer in any case (for example, "yEs" and "yes" are positive).')).toEqual(['tokens_ci', null]);
    expect(compares('In any case, print the sum.')).toEqual([null, null]);
    expect(compares('Your answer is correct if its absolute or relative error does not exceed 10−6.')).toEqual(['float', 1e-6]);
    expect(compares('The relative or absolute error should not exceed $$$10^{-9}$$$.')).toEqual(['float', 1e-9]);
    expect(compares('Абсолютная или относительная погрешность не должна превосходить 10 - 4.')).toEqual(['float', 1e-4]);
    expect(compares('The absolute value of each number does not exceed 10^9.')).toEqual([null, null]);
    expect(compares('Interaction\nPrint each letter in any case. The error is at most 1e-6.')).toEqual(['interactive', null]);
  });
});

describe('a problem made from a statement', () => {
  const base = { ...freshProblem('int main() {}\n'), std: 'c++20' as const };
  const make = (patch: object) => toProblem({ ...statement(''), ...patch }, base);

  it('takes what the statement says and keeps the rest', () => {
    const { problem, notes } = make({ checker: 'float', eps: 1e-4, url: 'https://codeforces.com/contest/1/problem/C' });
    expect(problem).toEqual({
      ...base, name: 'C. Test', url: 'https://codeforces.com/contest/1/problem/C', timeLimitMs: 2000, memoryLimitMb: 256, checker: 'float', eps: 1e-4,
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
    expect(toProblem({ ...statement(''), checker: 'interactive' }, { ...base, files: { 'interactor.cpp': '' } }).notes).toEqual([]);
  });
});
