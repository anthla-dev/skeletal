import type { ProgramResult, StressJob, StressMessage } from '../core/protocol';
import { createProgress, keptInput, readProgress, type Stage } from '../core/stress-progress';
import type { Control } from './control';
import { blankRun, type ProgramRun } from './runner';

export type RoundResults = Partial<Record<Stage, ProgramRun>>;

type Played =
  | { type: 'passed'; round: number }
  | { type: 'cancelled'; round: number }
  | { type: 'stopped'; round: number; results: RoundResults };

const POLL_MS = 100;
const START_TIMEOUT_MS = 30_000;

const asRuns = (results: Partial<Record<Stage, ProgramResult>>): RoundResults =>
  Object.fromEntries(Object.entries(results).map(([stage, result]) => [stage, { ...blankRun, ...result }]));

export function playRounds(control: Control, job: Omit<StressJob, 'progress'>, killAfterMs: Record<Stage, number>, onMatched: (runs: number) => void): Promise<Played> {
  const progress = createProgress();
  const w = new Worker(new URL('../workers/stress.worker.ts', import.meta.url), { type: 'module' });
  return new Promise<Played>((resolve, reject) => {
    let step = 0;
    let since = performance.now();
    let matched = job.from - 1;

    const finish = (settle: () => void) => {
      clearInterval(poll);
      control.abort = null;
      w.terminate();
      settle();
    };
    const report = (runs: number) => {
      if (runs <= matched) return;
      matched = runs;
      onMatched(runs);
    };
    const poll = setInterval(() => {
      const now = readProgress(progress);
      report(now.matched);
      const waited = performance.now() - since;
      if (now.step !== step) {
        step = now.step;
        since = performance.now();
      } else if (step === 0 && waited > START_TIMEOUT_MS) finish(() => reject(new Error(`the stress test did not start within ${START_TIMEOUT_MS / 1000} s`)));
      else if (step > 0 && waited > killAfterMs[now.stage]) {
        const cut = { ...blankRun, timedOut: true, wallMs: Math.round(waited) };
        const input = keptInput(progress);
        const made = now.stage === 'gen' ? {} : { gen: { ...blankRun, stdout: input, stdoutBytes: input.length } };
        finish(() => resolve({ type: 'stopped', round: matched + 1, results: { ...made, [now.stage]: cut } }));
      }
    }, POLL_MS);

    control.abort = () => finish(() => resolve({ type: 'cancelled', round: matched }));
    w.onmessage = (e: MessageEvent<StressMessage>) => {
      const m = e.data;
      report(m.type === 'passed' ? m.round : m.round - 1);
      finish(() => resolve(m.type === 'passed' ? m : { ...m, results: asRuns(m.results) }));
    };
    w.onerror = (e) => finish(() => reject(new Error(e.message || 'the stress test’s worker crashed')));
    w.postMessage({ ...job, progress });
  });
}
