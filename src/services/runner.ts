import { WAITS_MS } from '../core/once-there';
import type { ProgramJob, RunJob, RunnerMessage } from '../core/protocol';
import type { CaseResult } from '../core/run';
import type { Span, Transcript } from '../engine/contract';
import type { Run } from '../engine/judge';
import { closeReader, closeWriter, createPipe, createTranscript, readTranscript, watchPipes } from '../engine/shared';
import { pause, type Control } from './control';
import { engineModule } from './engine';
import type { Executable } from './executable';

export type ProgramRun = Run & { diff: CaseResult['diff']; stack: string; isDeep: boolean; hot: Span[] };

interface Program {
  done: Promise<ProgramRun>;
  stop: (why: Partial<ProgramRun>) => void;
}

interface Timing {
  killAfterMs: number;
  isMeasured: boolean;
}

const START_TIMEOUT_MS = 30_000;
const CHECK_TIMEOUT_MS = 60_000;
const IDLE_POLL_MS = 100;
const WARM_MS = 100;
const SETTLE_MS = 150;
const QUICK_MS = 10;

const empty = new Uint8Array(0);

let ended = 0;

const blankRun: ProgramRun = {
  exit: 0, trap: null, wallMs: 0, memoryBytes: 0, timedOut: false, error: null,
  stdout: empty, stderr: empty, stdoutBytes: 0, check: null, diff: null, stuck: false, endedAt: 0, stack: '', isDeep: false, hot: [],
};

function startProgram(job: Omit<RunJob, 'engine'>, killAfterMs: number): Program {
  let stop: Program['stop'] = () => {};
  const done = new Promise<ProgramRun>((resolve) => {
    let startedAt = 0;
    let endedAt = 0;
    let isDone = false;
    let w: Worker | null = null;
    const finish = (r: Partial<ProgramRun>) => {
      if (isDone) return;
      isDone = true;
      clearTimeout(timer);
      w?.terminate();
      if (job.stdout) closeWriter(job.stdout);
      if (job.stdin) closeReader(job.stdin);
      const cut = (r.timedOut || r.stuck) && startedAt ? { wallMs: Math.round(performance.now() - startedAt) } : {};
      resolve({ ...blankRun, ...cut, ...r, endedAt: endedAt || ++ended });
    };
    stop = finish;
    let timer = setTimeout(() => finish({ error: `the program did not start within ${START_TIMEOUT_MS / 1000} s` }), START_TIMEOUT_MS);
    const onMessage = (e: MessageEvent<RunnerMessage>) => {
      const m = e.data;
      if (m.type === 'started') {
        clearTimeout(timer);
        startedAt = performance.now();
        timer = setTimeout(() => finish({ timedOut: true }), killAfterMs);
      } else if (m.type === 'finished') {
        clearTimeout(timer);
        endedAt = ++ended;
        timer = setTimeout(() => finish({ error: `comparing the output took longer than ${CHECK_TIMEOUT_MS / 1000} s` }), CHECK_TIMEOUT_MS);
      } else {
        finish(m);
      }
    };
    const waits = [...WAITS_MS];
    const start = () => {
      if (isDone) return;
      w = new Worker(new URL('../workers/run.worker.ts', import.meta.url), { type: 'module' });
      w.onmessage = onMessage;
      w.onerror = (e) => {
        const wait = e.message || startedAt || !navigator.onLine ? undefined : waits.shift();
        if (wait === undefined) finish({ error: e.message || 'the runner worker crashed' });
        else setTimeout(start, wait);
      };
      w.postMessage({ ...job, engine: engineModule() } satisfies RunJob);
    };
    start();
  });
  return { done, stop: (why) => stop(why) };
}

const overflowed = (ran: ProgramRun) => ran.trap?.kind === 'STACK';

async function runOnce(control: Control, module: WebAssembly.Module, job: ProgramJob, killAfterMs: number): Promise<ProgramRun> {
  const program = startProgram({ args: [], stdin: null, stdout: null, transcript: null, files: {}, ...job, module }, killAfterMs);
  control.abort = () => program.stop({ error: 'cancelled' });
  const ran = await program.done;
  control.abort = null;
  return ran;
}

const longestRuns = new WeakMap<WebAssembly.Module, number>();

async function runWarm(control: Control, module: WebAssembly.Module, job: ProgramJob, killAfterMs: number): Promise<ProgramRun> {
  const longest = longestRuns.get(module) ?? 0;
  if (longest < WARM_MS) {
    const ran = await runOnce(control, module, job, WARM_MS);
    longestRuns.set(module, Math.max(longest, ran.wallMs));
    const isWarmEnough = !ran.timedOut && ran.wallMs < Math.max(QUICK_MS, 2 * longest);
    if (isWarmEnough || ran.error || overflowed(ran)) return ran;
    await pause(SETTLE_MS, control);
    if (control.cancelled) return { ...ran, error: 'cancelled' };
  }
  return runOnce(control, module, job, killAfterMs);
}

export async function run(control: Control, program: Executable, job: ProgramJob, { killAfterMs, isMeasured }: Timing): Promise<ProgramRun> {
  const runModule = isMeasured ? runWarm : runOnce;
  const ran = await runModule(control, program.module, job, killAfterMs);
  if (!overflowed(ran)) return ran;
  const deep = control.cancelled ? null : await program.deep();
  if (control.cancelled) return { ...ran, error: 'cancelled' };
  return deep ? { ...await runModule(control, deep, job, killAfterMs), isDeep: true } : ran;
}

interface Interaction<T> {
  program: T;
  interactor: T;
}

type Talk = Interaction<ProgramRun> & { transcript: Transcript };

async function interactOnce(control: Control, modules: Interaction<WebAssembly.Module>, job: ProgramJob, files: RunJob['files'], killAfterMs: number): Promise<Talk> {
  const toInteractor = createPipe();
  const toProgram = createPipe();
  const log = createTranscript();
  const p = startProgram({ args: [], files: {}, ...job, module: modules.program, stdin: toProgram, stdout: toInteractor, transcript: { log, side: 'program' } }, killAfterMs);
  const i = startProgram({ ...job, args: Object.keys(files), files, module: modules.interactor, stdin: toInteractor, stdout: toProgram, transcript: { log, side: 'interactor' } }, killAfterMs);
  let saidUntilStopped: Transcript | null = null;
  const stopBoth = (why: Partial<ProgramRun>) => {
    saidUntilStopped ??= readTranscript(log);
    p.stop(why);
    i.stop(why);
  };
  control.abort = () => stopBoth({ error: 'cancelled' });
  const watched = watchPipes(toInteractor, toProgram);
  const poll = setInterval(() => {
    if (watched.areStuck()) stopBoth({ stuck: true });
  }, IDLE_POLL_MS);
  const [program, interactor] = await Promise.all([p.done, i.done]);
  clearInterval(poll);
  watched.stop();
  control.abort = null;
  return { program, interactor, transcript: saidUntilStopped ?? readTranscript(log) };
}

const noteDeep = (ran: Talk, modules: Interaction<WebAssembly.Module>, programs: Interaction<Executable>): Talk => ({
  ...ran,
  program: { ...ran.program, isDeep: modules.program !== programs.program.module },
  interactor: { ...ran.interactor, isDeep: modules.interactor !== programs.interactor.module },
});

export async function interact(control: Control, programs: Interaction<Executable>, job: ProgramJob, files: RunJob['files'], killAfterMs: number): Promise<Talk> {
  let modules = { program: programs.program.module, interactor: programs.interactor.module };
  for (;;) {
    const ran = noteDeep(await interactOnce(control, modules, job, files, killAfterMs), modules, programs);
    if (!overflowed(ran.program) && !overflowed(ran.interactor)) return ran;
    const deeper = async (side: keyof typeof modules) => (overflowed(ran[side]) && !control.cancelled ? await programs[side].deep() : null) ?? modules[side];
    const next = { program: await deeper('program'), interactor: await deeper('interactor') };
    if (control.cancelled) return { ...ran, program: { ...ran.program, error: 'cancelled' } };
    if (next.program === modules.program && next.interactor === modules.interactor) return ran;
    modules = next;
  }
}
