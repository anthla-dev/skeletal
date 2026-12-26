import { codeOf } from '../core/includes';
import type { Problem, TestCase } from '../core/problem';
import type { CaseResult } from '../core/run';
import { CODEFORCES_GCC } from '../engine/contract';
import { judgeAnswer, judgeRequest } from '../engine/judge';
import { cancel, newControl, type Control } from './control';
import { send, type Reply } from './explorer';
import { askChecker } from './judge';
import { createStore, type Store } from './store';

export interface GccCheck {
  problem: Problem;
  test: TestCase;
  result: CaseResult | null;
}

const DECIDES = ['std', 'source', 'files', 'checker', 'eps', 'timeLimitMs'] as const;

const isCurrent = ({ problem, test }: GccCheck, now: Problem) =>
  now.tests.includes(test) && DECIDES.every((key) => problem[key] === now[key]);

async function judge(control: Control, problem: Problem, test: TestCase, { status, text }: Reply): Promise<CaseResult> {
  const { timeLimitMs, checker, eps } = problem;
  const rules = { timeLimitMs, checker, eps, expected: test.expected };
  let opinion = judgeAnswer(rules, status, text, null);
  if ('toCheck' in opinion) opinion = judgeAnswer(rules, status, text, await askChecker(control, problem, test, opinion.toCheck));
  if ('toCheck' in opinion) throw new Error('the checker did not decide');
  return { id: test.id, ...opinion.outcome };
}

function askGcc(problem: Problem, test: TestCase) {
  const control = newControl();
  const question = send(CODEFORCES_GCC[problem.std].id, judgeRequest(codeOf(problem), test.input));
  control.abort = question.cancel;
  const result = question.reply
    .then((reply) => reply && judge(control, problem, test, reply))
    .catch((err: unknown): CaseResult | null =>
      (control.cancelled ? null : { id: test.id, verdict: 'IE', reason: String((err as Error)?.message ?? err) }));
  return { result, cancel: () => cancel(control) };
}

export function createGccChecks(problem: Store<Problem>) {
  const checks = createStore<Record<string, GccCheck>>({});
  const asking = new Map<string, () => void>();

  const drop = (id: string) => {
    asking.get(id)?.();
    asking.delete(id);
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

    async ask(id: string) {
      const current = problem.get();
      const test = current.tests.find((t) => t.id === id);
      if (!test) return;
      drop(id);
      const { result, cancel: stop } = askGcc(current, test);
      asking.set(id, stop);
      checks.update((all) => ({ ...all, [id]: { problem: current, test, result: null } }));
      const said = await result;
      if (asking.get(id) !== stop) return;
      asking.delete(id);
      if (said) checks.update((all) => ({ ...all, [id]: { problem: current, test, result: said } }));
      else drop(id);
    },
  };
}
