import type { ObservedRun } from '../core/classify';
import { closeReader, closeWriter, createPipe, pipeState, stuck } from '../core/pipe';
import type { ProgramJob, RunJob, RunnerMessage } from '../core/protocol';
import type { CaseResult } from '../core/run';
import { createTranscript, readTranscript, type Transcript } from '../core/transcript';
import type { Control } from './control';
import type { Executable } from './executable';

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

interface Program {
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

export const blankRun: ProgramRun = {
  exit: 0, trap: null, wallMs: 0, memoryBytes: 0, timedOut: false, error: null,
  stdout: empty, stderr: empty, stdoutBytes: 0, check: null, diff: null, stuck: false, endedAt: 0,
};

function startProgram(job: RunJob, timing: Timing): Program {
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
      resolve({ ...blankRun, ...cut, ...r, endedAt: endedAt || performance.now() });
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

const overflowed = (ran: ProgramRun) => ran.trap?.kind === 'STACK';

export async function runOnce(control: Control, module: WebAssembly.Module, job: ProgramJob, timing: Timing): Promise<ProgramRun> {
  const program = startProgram({ args: [], stdin: null, stdout: null, transcript: null, files: {}, ...job, module }, timing);
  control.abort = () => program.stop({ error: 'cancelled' });
  const ran = await program.done;
  control.abort = null;
  return ran;
}

export async function run(control: Control, program: Executable, job: ProgramJob, timing: Timing): Promise<ProgramRun> {
  const ran = await runOnce(control, program.module, job, timing);
  if (!overflowed(ran)) return ran;
  const deep = control.cancelled ? null : await program.deep(job);
  if (control.cancelled) return { ...ran, error: 'cancelled' };
  return deep ? runOnce(control, deep, job, timing) : ran;
}

interface Interaction<T> {
  program: T;
  interactor: T;
}

type Talk = Interaction<ProgramRun> & { transcript: Transcript };

async function interactOnce(control: Control, modules: Interaction<WebAssembly.Module>, job: ProgramJob, files: RunJob['files'], timing: Timing): Promise<Talk> {
  const toInteractor = createPipe();
  const toProgram = createPipe();
  const log = createTranscript();
  const p = startProgram({ args: [], files: {}, ...job, module: modules.program, stdin: toProgram, stdout: toInteractor, transcript: { log, side: 'program' } }, timing);
  const i = startProgram({ ...job, args: Object.keys(files), files, module: modules.interactor, stdin: toInteractor, stdout: toProgram, transcript: { log, side: 'interactor' } }, timing);
  const stopBoth = (why: Partial<ProgramRun>) => {
    p.stop(why);
    i.stop(why);
  };
  control.abort = () => stopBoth({ error: 'cancelled' });
  let before = [pipeState(toInteractor), pipeState(toProgram)] as const;
  const poll = setInterval(() => {
    const after = [pipeState(toInteractor), pipeState(toProgram)] as const;
    if (stuck([...before], [...after])) stopBoth({ stuck: true });
    before = after;
  }, IDLE_POLL_MS);
  const [program, interactor] = await Promise.all([p.done, i.done]);
  clearInterval(poll);
  control.abort = null;
  return { program, interactor, transcript: readTranscript(log) };
}

export async function interact(control: Control, programs: Interaction<Executable>, job: ProgramJob, files: RunJob['files'], timing: Timing): Promise<Talk> {
  let modules = { program: programs.program.module, interactor: programs.interactor.module };
  for (;;) {
    const ran = await interactOnce(control, modules, job, files, timing);
    if (!overflowed(ran.program) && !overflowed(ran.interactor)) return ran;
    const deeper = async (side: keyof typeof modules) => (overflowed(ran[side]) && !control.cancelled ? await programs[side].deep(job) : null) ?? modules[side];
    const next = { program: await deeper('program'), interactor: await deeper('interactor') };
    if (control.cancelled) return { ...ran, program: { ...ran.program, error: 'cancelled' } };
    if (next.program === modules.program && next.interactor === modules.interactor) return ran;
    modules = next;
  }
}
