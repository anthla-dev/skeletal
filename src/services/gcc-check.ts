import type { Problem, TestCase } from '../core/problem';
import type { CaseResult } from '../core/run';
import { askGcc, type GccQuestion } from '../engine/page.js';
import { createStore, type Store } from './store';

export interface GccCheck {
  problem: Problem;
  test: TestCase;
  result: CaseResult | null;
}

const DECIDES = ['std', 'source', 'files', 'checker', 'eps', 'timeLimitMs'] as const;

const isCurrent = ({ problem, test }: GccCheck, now: Problem) =>
  now.tests.includes(test) && DECIDES.every((key) => problem[key] === now[key]);

export function createGccChecks(problem: Store<Problem>) {
  const checks = createStore<Record<string, GccCheck>>({});
  const questions = new Map<string, GccQuestion>();

  const drop = (id: string) => {
    questions.get(id)?.cancel();
    questions.delete(id);
    if (!checks.get()[id]) return;
    checks.update((all) => {
      const rest = { ...all };
      delete rest[id];
      return rest;
    });
  };

  problem.subscribe(() => {
    for (const [id, made] of Object.entries(checks.get())) if (!isCurrent(made, problem.get())) drop(id);
  });

  return {
    checks,
    cancel: drop,

    ask(id: string) {
      const current = problem.get();
      const test = current.tests.find((t) => t.id === id);
      if (!test) return;
      drop(id);
      const show = (result: CaseResult | null) => checks.update((all) => ({ ...all, [id]: { problem: current, test, result } }));
      show(null);
      questions.set(id, askGcc(current, test, show));
    },
  };
}
