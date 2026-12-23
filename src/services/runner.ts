import type { ObservedRun } from '../core/classify';
import { closeReader, closeWriter, createPipe, pipeState, stuck } from '../core/pipe';
import type { RunJob, RunnerMessage } from '../core/protocol';
import type { CaseResult } from '../core/run';

export type ProgramRun = Omit<ObservedRun, 'memoryKb' | 'stderr'> & {
  memoryBytes: number;
  stdout: Uint8Array;
  stderr: Uint8Array;
  stdoutBytes: number;
  check: Extract<RunnerMessage, { type: 'result' }>['check'];
  diff: CaseResult['diff'];
  stuck: boolean;
  endedAt: number;
};

export interface Program {
  done: Promise<ProgramRun>;
  stop: (why: Partial<ProgramRun>) => void;
}

interface Timing {
  killAfterMs: number;
  stopAfterMs: number | null;
}

const START_TIMEOUT_MS = 30_000;
const CHECK_TIMEOUT_MS = 60_000;
const IDLE_POLL_MS = 100;

const empty = new Uint8Array(0);

const blank: ProgramRun = {
  exit: 0, trap: null, wallMs: 0, memoryBytes: 0, timedOut: false, error: null,
  stdout: empty, stderr: empty, stdoutBytes: 0, check: null, diff: null, stuck: false, endedAt: 0,
};

export const plainJob = (job: Omit<RunJob, 'args' | 'stdin' | 'stdout' | 'files'> & Partial<RunJob>): RunJob =>
  ({ args: [], stdin: null, stdout: null, files: {}, ...job });

export function startProgram(job: RunJob, timing: Timing): Program {
  const w = new Worker(new URL('../workers/run.worker.ts', import.meta.url), { type: 'module' });
  let stop: Program['stop'] = () => {};
  const done = new Promise<ProgramRun>((resolve) => {
    let startedAt = 0;
    let endedAt = 0;
    let ended = false;
    const finish = (r: Partial<ProgramRun>) => {
      if (ended) return;
      ended = true;
      clearTimeout(timer);
      w.terminate();
      if (job.stdout) closeWriter(job.stdout);
      if (job.stdin) closeReader(job.stdin);
      const cut = (r.timedOut || r.stuck) && startedAt ? { wallMs: Math.round(performance.now() - startedAt) } : {};
      resolve({ ...blank, ...cut, ...r, endedAt: endedAt || performance.now() });
    };
    stop = finish;
    let timer = setTimeout(() => finish({ error: `the program did not start within ${START_TIMEOUT_MS / 1000} s` }), START_TIMEOUT_MS);
    w.onmessage = (e: MessageEvent<RunnerMessage>) => {
      const m = e.data;
      if (m.type === 'started') {
        clearTimeout(timer);
        startedAt = performance.now();
        timer = timing.stopAfterMs === null
          ? setTimeout(() => finish({ timedOut: true }), timing.killAfterMs)
          : setTimeout(() => finish({}), timing.stopAfterMs);
      } else if (m.type === 'finished') {
        clearTimeout(timer);
        endedAt = performance.now();
        timer = setTimeout(() => finish({ error: `comparing the output took longer than ${CHECK_TIMEOUT_MS / 1000} s` }), CHECK_TIMEOUT_MS);
      } else {
        finish(m);
      }
    };
    w.onerror = (e) => finish({ error: e.message || 'the runner worker crashed' });
    w.postMessage(job);
  });
  return { done, stop: (why) => stop(why) };
}

interface Interaction {
  program: Program;
  interactor: Program;
}

export function startInteraction(program: RunJob, interactor: RunJob, timing: Timing): Interaction {
  const toInteractor = createPipe();
  const toProgram = createPipe();
  const p = startProgram({ ...program, stdin: toProgram, stdout: toInteractor }, timing);
  const i = startProgram({ ...interactor, stdin: toInteractor, stdout: toProgram }, timing);
  let before = [pipeState(toInteractor), pipeState(toProgram)] as const;
  const poll = setInterval(() => {
    const after = [pipeState(toInteractor), pipeState(toProgram)] as const;
    if (stuck([...before], [...after])) {
      p.stop({ stuck: true });
      i.stop({ stuck: true });
    }
    before = after;
  }, IDLE_POLL_MS);
  void Promise.all([p.done, i.done]).then(() => clearInterval(poll));
  return { program: p, interactor: i };
}
