import { withoutColors } from '../core/ansi';
import { check } from '../core/checkers';
import { diffWindow } from '../core/diff';
import { CODEFORCES_GCC, CORE_SLOWDOWN, EXPLORER_HOST, KILLED, MEMORY_CUT, OUTPUT_CUT, runRequest, signalMessage, type Answer } from '../core/explorer';
import { SOURCE } from '../core/files';
import { formatTime, tail } from '../core/format';
import { codeOf } from '../core/includes';
import { LIMITS } from '../core/limits';
import type { Problem, TestCase } from '../core/problem';
import type { CaseResult } from '../core/run';
import type { Verdict } from '../core/verdicts';
import { cancel, newControl, type Control } from './control';
import { CANCELLED, send } from './explorer';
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

async function judgeAnswer(control: Control, problem: Problem, test: TestCase, answer: Answer): Promise<CaseResult> {
  const verdict = (name: Verdict, reason: string, more: Partial<CaseResult> = {}): CaseResult => ({ id: test.id, verdict: name, reason, ...more });
  if (!answer.ran) {
    const { stdout, stderr, timedOut } = answer.build ?? answer;
    if (timedOut) return verdict('IE', `${EXPLORER_HOST} stopped the compiler because it took too long`);
    const said = withoutColors(stdout + stderr);
    return verdict('CE', said.split('\n').find((line) => /error/.test(line)) ?? '', { stderr: said });
  }
  const { stdout, ms, code } = answer;
  const [stderr, stderrTruncated] = tail(answer.stderr, LIMITS.shownStderrChars);
  const printed: Partial<CaseResult> = {
    ...(ms !== null && { timeMs: ms }),
    stdout: stdout.slice(0, LIMITS.shownStdoutChars),
    stdoutBytes: new Blob([stdout]).size,
    stdoutTruncated: stdout.length > LIMITS.shownStdoutChars,
    stderr,
    stderrTruncated,
  };
  if (answer.truncated) return verdict('IE', OUTPUT_CUT, printed);
  if (answer.timedOut) return verdict('TLE', `${EXPLORER_HOST} stopped the program because it took too long`, printed);
  if (code === KILLED) return verdict('IE', MEMORY_CUT, printed);
  if (code !== 0) return verdict('RE', signalMessage(code) ?? `exit code ${code}`, printed);
  const took = ms ?? 0;
  if (took > CORE_SLOWDOWN * problem.timeLimitMs) return verdict('TLE', `took ${formatTime(took)} there, over ${CORE_SLOWDOWN} times the time limit of ${formatTime(problem.timeLimitMs)}`, printed);
  const slow = took > problem.timeLimitMs ? `took ${formatTime(took)} there, over the time limit of ${formatTime(problem.timeLimitMs)}; programs get half a processor core there, so it may still be fast enough` : null;
  if (problem.checker === 'custom') return { ...await askChecker(control, problem, test, stdout, slow), id: test.id, ...printed };
  if (!test.expected?.trim()) return verdict('RAN', `no expected output to compare against${slow ? `; ${slow}` : ''}`, printed);
  const { ok, message, expectedLine, actualLine } = check(problem.checker, test.expected, stdout, problem.eps);
  if (ok) return verdict(slow ? 'SLOW' : 'AC', slow ?? '', { ...printed, checkMessage: message });
  return verdict('WA', '', { ...printed, checkMessage: message, diff: diffWindow(test.expected, stdout, expectedLine, actualLine) });
}

function askGcc(problem: Problem, test: TestCase) {
  const control = newControl();
  const { source, std, files } = codeOf(problem);
  const build = { gcc: CODEFORCES_GCC[std], name: SOURCE, source, args: [`-std=${std}`, '-O2', '-DONLINE_JUDGE'], files };
  const asked = send(build, runRequest(build, test.input));
  control.abort = asked.cancel;
  const failed = (reason: string): CaseResult => ({ id: test.id, verdict: 'IE', reason });
  const result = asked.result
    .then((answer) => {
      if (!('error' in answer)) return judgeAnswer(control, problem, test, answer);
      return answer.error === CANCELLED ? null : failed(answer.error);
    })
    .catch((err: unknown) => (control.cancelled ? null : failed(String((err as Error)?.message ?? err))));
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
