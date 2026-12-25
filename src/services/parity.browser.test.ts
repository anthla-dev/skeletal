import { describe, expect, it } from 'vitest';
import { CORPUS } from '../../parity/corpus';
import GCC from '../../parity/gcc.json';
import type { CaseResult } from '../core/run';
import { startRun } from './judge';

const SOURCES = import.meta.glob<string>('/parity/programs/*.cpp', { query: '?raw', import: 'default', eager: true });

const VERDICTS: Record<string, CaseResult['verdict']> = { 'exit 0': 'AC', never: 'TLE' };

const recorded = GCC as Record<string, { runs: { ends: string; stdout: string }[] } | undefined>;

function judge(request: Parameters<typeof startRun>[0]): Promise<CaseResult[] | string> {
  return new Promise((resolve) => {
    const results: CaseResult[] = [];
    startRun(request, (event) => {
      if (event.type === 'caseFinished') results.push(event.result);
      if (event.type === 'failed') resolve(event.message);
      if (event.type === 'finished') resolve(event.summary.verdict === 'CE' ? request.tests.map(({ id }) => ({ id, verdict: 'CE', reason: '' })) : results);
    });
  });
}

describe('contest programs get the verdict that GCC gives them, or a known reason why not', () => {
  for (const { name, std, cases } of CORPUS) {
    const why = cases.find(({ differs }) => differs)?.differs?.why;
    it(`${name}, in ${std}${why ? `, except that ${why}` : ''}`, async () => {
      const gcc = recorded[`${name} ${std}`];
      const source = SOURCES[`/parity/programs/${name}.cpp`];
      expect(gcc?.runs, 'record what GCC does with parity/record.ts').toHaveLength(cases.length);
      const results = await judge({
        std,
        source: source ?? '',
        files: {},
        tests: cases.map(({ input }, i) => ({ id: String(i), input, expected: gcc?.runs[i]?.stdout ?? '' })),
        timeLimitMs: 3000,
        memoryLimitMb: 256,
        checker: 'exact',
        eps: 0,
      });
      const wanted = cases.map(({ input, differs }, i) => {
        const verdict = VERDICTS[gcc?.runs[i]?.ends ?? ''] ?? 'RE';
        return { input, verdict: differs?.verdict ?? verdict };
      });
      const got = typeof results === 'string' ? results : results.map((r, i) => ({ input: cases[i]?.input, verdict: r.verdict, ...(r.verdict !== wanted[i]?.verdict && { reason: r.reason, message: r.checkMessage }) }));
      expect(got).toEqual(wanted);
    }, 120_000);
  }

  it('covers every program in the folder once per standard', () => {
    const names = new Set(CORPUS.map(({ name }) => `/parity/programs/${name}.cpp`));
    expect(Object.keys(SOURCES).filter((path) => !names.has(path))).toEqual([]);
    expect(Object.keys(recorded).sort()).toEqual(CORPUS.map(({ name, std }) => `${name} ${std}`).sort());
  });
});
