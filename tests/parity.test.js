import { describe, expect, it } from 'vitest';
import GCC from '../parity/gcc.json';
import PROGRAMS from '../parity/programs.json';
import { judge, problem, results } from './services.js';

const SOURCES = import.meta.glob('/parity/programs/*.cpp', { query: '?raw', import: 'default', eager: true });

const VERDICTS = { 'exit 0': 'AC', never: 'TLE' };

async function endsOf(asked) {
  const events = await judge(asked);
  const { type, message, summary } = events.at(-1);
  if (type === 'failed') return message;
  return summary.verdict === 'CE' ? asked.tests.map(() => ({ verdict: 'CE', reason: '' })) : results(events);
}

describe('contest programs get the verdict that GCC gives them, or a known reason why not', () => {
  for (const { name, std, inputs, differs } of PROGRAMS) {
    it(`${name}, in ${std}${differs ? `, except that ${differs.why}` : ''}`, async () => {
      const { runs } = GCC[`${name} ${std}`] ?? { runs: [] };
      expect(runs, `cargo site record ${name} writes down what GCC does`).toHaveLength(inputs.length);
      const tests = inputs.map((input, i) => ({ input, expected: runs[i].stdout }));
      const ends = await endsOf(problem(SOURCES[`/parity/programs/${name}.cpp`], { std, tests, timeLimitMs: 3000, checker: 'exact' }));
      const wanted = inputs.map((input, i) => ({ input, verdict: differs?.verdict ?? VERDICTS[runs[i].ends] ?? 'RE' }));
      const got = typeof ends === 'string' ? ends : ends.map(({ verdict, reason, checkMessage: message }, i) =>
        ({ input: inputs[i], verdict, ...(verdict !== wanted[i].verdict && { reason, message }) }));
      expect(got).toEqual(wanted);
    }, 120_000);
  }
});
