import { beforeEach, describe, expect, it, vi } from 'vitest';
import { freshProblem, withCaseChanged, type Problem, type TestCase } from '../core/problem';
import type { CaseResult } from '../core/run';
import { createGccChecks } from './gcc-check';
import { createStore } from './store';

const fake = vi.hoisted(() => ({
  asked: [] as { problem: Problem; test: TestCase; answer: (result: CaseResult) => void; cancelled: boolean }[],
}));

vi.mock('../engine/page.js', () => ({
  askGcc: (problem: Problem, test: TestCase, answer: (result: CaseResult) => void) => {
    const question = { problem, test, answer, cancelled: false };
    fake.asked.push(question);
    return { cancel: () => { question.cancelled = true; } };
  },
}));

const SOURCE = '#include "lib.h"\nint main() {}\n';

function start() {
  const fresh = freshProblem(SOURCE);
  const id = fresh.tests[0]!.id;
  const problem = createStore<Problem>({ ...withCaseChanged(fresh, id, { input: '1 2\n', expected: '3' }), files: { 'lib.h': '#pragma once\n' } });
  const gcc = createGccChecks(problem);
  const edit = (change: Partial<Problem>) => problem.update((p) => ({ ...p, ...change }));
  return { problem, gcc, id, edit, check: () => gcc.checks.get()[id], said: () => gcc.checks.get()[id]?.result };
}

const accepted = (id: string): CaseResult => ({ id, verdict: 'AC', reason: '' });

beforeEach(() => {
  fake.asked = [];
});

describe('checking a case with the GCC of Codeforces', () => {
  it('asks about one case of the open problem, and shows the answer with it', () => {
    const t = start();
    t.gcc.ask('gone');
    expect(fake.asked).toEqual([]);
    t.gcc.ask(t.id);
    expect(fake.asked).toMatchObject([{ problem: { source: SOURCE }, test: { id: t.id, input: '1 2\n', expected: '3' } }]);
    expect(t.check()).toMatchObject({ result: null });
    fake.asked[0]!.answer(accepted(t.id));
    expect(t.said()).toEqual(accepted(t.id));
  });

  it('forgets an answer once it is about something else, and stops asking', () => {
    const changes: ((t: ReturnType<typeof start>) => void)[] = [
      (t) => t.edit({ source: 'int main() { return 0; }\n' }),
      (t) => t.edit({ std: 'c++20' }),
      (t) => t.edit({ timeLimitMs: 500 }),
      (t) => t.edit({ files: { 'lib.h': '' } }),
      (t) => t.edit({ checker: 'lines' }),
      (t) => t.edit({ eps: 0.5 }),
      (t) => t.edit({ tests: [] }),
      (t) => t.problem.update((p) => withCaseChanged(p, t.id, { input: '5 5\n' })),
    ];
    for (const change of changes) {
      const t = start();
      t.gcc.ask(t.id);
      change(t);
      expect(t.check()).toBeUndefined();
      expect(fake.asked.at(-1)!.cancelled).toBe(true);
    }
    const kept = start();
    kept.gcc.ask(kept.id);
    fake.asked.at(-1)!.answer(accepted(kept.id));
    kept.edit({ name: 'A. Sum', memoryLimitMb: 64 });
    expect(kept.said()?.verdict).toBe('AC');
    kept.edit({ source: `${SOURCE}\n` });
    expect(kept.check()).toBeUndefined();
  });

  it('gives up on a question once it is asked again, and on Cancel', () => {
    const t = start();
    t.gcc.ask(t.id);
    t.gcc.ask(t.id);
    expect(fake.asked.map(({ cancelled }) => cancelled)).toEqual([true, false]);
    fake.asked[1]!.answer(accepted(t.id));
    expect(t.said()?.verdict).toBe('AC');
    t.gcc.ask(t.id);
    expect(t.check()).toMatchObject({ result: null });
    t.gcc.cancel(t.id);
    expect(fake.asked[2]!.cancelled).toBe(true);
    expect(t.check()).toBeUndefined();
  });
});
