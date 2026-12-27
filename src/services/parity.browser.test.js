import { describe, expect, it } from 'vitest';
import { CORPUS } from '../../parity/corpus';
import GCC from '../../parity/gcc.json';
import { judge, problem, results } from './runs.test-support.js';

const SOURCES = import.meta.glob('/parity/programs/*.cpp', { query: '?raw', import: 'default', eager: true });

const VERDICTS = { 'exit 0': 'AC', never: 'TLE' };

async function endsOf(asked) {
  const events = await judge(asked);
  const { type, message, summary } = events.at(-1);
  if (type === 'failed') return message;
  return summary.verdict === 'CE' ? asked.tests.map(() => ({ verdict: 'CE', reason: '' })) : results(events);
}

describe('contest programs get the verdict that GCC gives them, or a known reason why not', () => {
  for (const { name, std, cases } of CORPUS) {
    const why = cases.find(({ differs }) => differs)?.differs?.why;
    it(`${name}, in ${std}${why ? `, except that ${why}` : ''}`, async () => {
      const { runs } = GCC[`${name} ${std}`] ?? { runs: [] };
      expect(runs, 'record what GCC does with parity/record.ts').toHaveLength(cases.length);
      const tests = cases.map(({ input }, i) => ({ id: String(i), input, expected: runs[i].stdout }));
      const ends = await endsOf(problem(SOURCES[`/parity/programs/${name}.cpp`], { std, tests, timeLimitMs: 3000, checker: 'exact' }));
      const wanted = cases.map(({ input, differs }, i) => ({ input, verdict: differs?.verdict ?? VERDICTS[runs[i].ends] ?? 'RE' }));
      const got = typeof ends === 'string' ? ends : ends.map(({ verdict, reason, checkMessage: message }, i) =>
        ({ input: cases[i].input, verdict, ...(verdict !== wanted[i].verdict && { reason, message }) }));
      expect(got).toEqual(wanted);
    }, 120_000);
  }

  it('covers every program in the folder once per standard', () => {
    const names = new Set(CORPUS.map(({ name }) => `/parity/programs/${name}.cpp`));
    expect(Object.keys(SOURCES).filter((path) => !names.has(path))).toEqual([]);
    expect(Object.keys(GCC).sort()).toEqual(CORPUS.map(({ name, std }) => `${name} ${std}`).sort());
  });
});
