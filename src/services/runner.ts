import { WAITS_MS } from '../core/once-there.js';
import type { CaseResult } from '../core/run';
import type { Job, Place, Said, Side, Span, Transcript } from '../engine/contract';
import type { Run } from '../engine/judge';
import { closeReader, closeWriter, createPipe, createTranscript, readTranscript, watchPipes } from '../engine/shared';
import { pause, type Control } from './control';
import { prepareWorker, returnWorker, takeWorker } from './run-worker.js';

export type ProgramRun = Run & { diff: CaseResult['diff']; crash: Place[]; hot: Span[] };

type Changes = Pick<Job, 'isDeep' | 'sampling'>;

interface Copy extends Changes {
  linked: SharedArrayBuffer;
  module: WebAssembly.Module | null;
  longestMs: number;
}

export interface Executable {
  plain: Copy;
  deep: Copy;
}

export interface ProgramJob extends Pick<Job, 'outputLimit' | 'keepStdout' | 'checker' | 'eps' | 'sources'> {
  args?: string[];
  files?: Record<string, Uint8Array>;
  input: Uint8Array;
  expected: string | null;
}

interface Pipes {
  stdin: SharedArrayBuffer;
  stdout: SharedArrayBuffer;
  log: SharedArrayBuffer;
  side: Side;
}

type Message = { module: WebAssembly.Module } | { said: string; enclosed: Uint8Array[] };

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
const NOT_LOADED = 'couldn’t load the runner. Check your connection, then try again.';

const switchesStacks = 'promising' in WebAssembly;
const empty = new Uint8Array(0);

let running = 0;
let ended = 0;

const blankRun: ProgramRun = {
  exit: 0, trap: null, wallMs: 0, memoryBytes: 0, timedOut: false, error: null,
  stdout: empty, stderr: empty, stdoutBytes: 0, check: null, diff: null, stuck: false, endedAt: 0, crash: [], hot: [],
};

export function executable(linked: SharedArrayBuffer, sampling: Job['sampling'] = null): Executable {
  const copy = (isDeep: boolean): Copy => ({ linked, isDeep, sampling, module: null, longestMs: 0 });
  return { plain: copy(false), deep: copy(true) };
}

function orderFor({ linked, isDeep, sampling, module }: Copy, { args = [], files = {}, input, expected, ...rest }: ProgramJob, pipes: Pipes | null) {
  const job: Job = {
    ...rest, args, isDeep, sampling, fileNames: Object.keys(files), hasExpected: expected !== null, side: pipes?.side ?? null, willGoDeeper: switchesStacks && !isDeep,
  };
  return {
    module,
    memories: pipes ? [linked, pipes.stdin, pipes.stdout, pipes.log] : [linked],
    letters: [...Object.values(files), JSON.stringify(job), input, expected ?? ''],
  };
}

function startProgram(copy: Copy, job: ProgramJob, pipes: Pipes | null, killAfterMs: number): Program {
  let stop: Program['stop'] = () => {};
  const done = new Promise<ProgramRun>((resolve) => {
    let startedAt = 0;
    let endedAt = 0;
    let isDone = false;
    let worker: Worker | null = null;
    running++;
    const end = () => {
      if (endedAt) return;
      endedAt = ++ended;
      running--;
    };
    const finish = (r: Partial<ProgramRun>, ranMs = Infinity) => {
      if (isDone) return;
      isDone = true;
      clearTimeout(timer);
      if (worker) returnWorker(worker, ranMs);
      if (pipes) {
        closeWriter(pipes.stdout);
        closeReader(pipes.stdin);
      }
      end();
      if (!running) void prepareWorker();
      const cut = (r.timedOut || r.stuck) && startedAt ? { wallMs: Math.round(performance.now() - startedAt) } : {};
      resolve({ ...blankRun, ...cut, ...r, endedAt });
    };
    stop = finish;
    let timer = setTimeout(() => finish({ error: `the program did not start within ${START_TIMEOUT_MS / 1000} s` }), START_TIMEOUT_MS);
    const onMessage = ({ data }: MessageEvent<Message>) => {
      if ('module' in data) {
        copy.module = data.module;
        return;
      }
      const said = JSON.parse(data.said) as Said;
      if (said.type === 'started') {
        clearTimeout(timer);
        startedAt = performance.now();
        timer = setTimeout(() => finish({ timedOut: true }), killAfterMs);
      } else if (said.type === 'finished') {
        clearTimeout(timer);
        end();
        timer = setTimeout(() => finish({ error: `comparing the output took longer than ${CHECK_TIMEOUT_MS / 1000} s` }), CHECK_TIMEOUT_MS);
      } else if (said.type === 'sampled') finish({ hot: said.hot });
      else finish({ ...said, stdout: data.enclosed[0], stderr: data.enclosed[1] }, said.trap ? Infinity : said.wallMs);
    };
    const waits = [...WAITS_MS];
    const start = async () => {
      const taken: Worker | null = await takeWorker().catch(() => null);
      if (isDone || !taken) {
        taken?.terminate();
        finish({ error: NOT_LOADED });
        return;
      }
      worker = taken;
      worker.onmessage = onMessage;
      worker.onerror = ({ message }) => {
        const wait = message || startedAt || !navigator.onLine ? undefined : waits.shift();
        if (wait === undefined) finish({ error: message || 'the runner worker crashed' });
        else setTimeout(start, wait);
      };
      worker.postMessage(orderFor(copy, job, pipes));
    };
    void start();
  });
  return { done, stop: (why) => stop(why) };
}

const overflowed = (ran: ProgramRun) => ran.trap?.kind === 'STACK';

async function runOnce(control: Control, copy: Copy, job: ProgramJob, killAfterMs: number): Promise<ProgramRun> {
  const program = startProgram(copy, job, null, killAfterMs);
  control.abort = () => program.stop({ error: 'cancelled' });
  const ran = await program.done;
  control.abort = null;
  return ran;
}

async function runWarm(control: Control, copy: Copy, job: ProgramJob, killAfterMs: number): Promise<ProgramRun> {
  if (copy.longestMs < WARM_MS) {
    const ran = await runOnce(control, copy, job, WARM_MS);
    const isWarmEnough = !ran.timedOut && ran.wallMs < Math.max(QUICK_MS, 2 * copy.longestMs);
    copy.longestMs = Math.max(copy.longestMs, ran.wallMs);
    if (isWarmEnough || ran.error || overflowed(ran)) return ran;
    await pause(SETTLE_MS, control);
    if (control.cancelled) return { ...ran, error: 'cancelled' };
  }
  return runOnce(control, copy, job, killAfterMs);
}

export async function run(control: Control, program: Executable, job: ProgramJob, { killAfterMs, isMeasured }: Timing): Promise<ProgramRun> {
  const runCopy = isMeasured ? runWarm : runOnce;
  const ran = await runCopy(control, program.plain, job, killAfterMs);
  if (!overflowed(ran) || !switchesStacks) return ran;
  return control.cancelled ? { ...ran, error: 'cancelled' } : runCopy(control, program.deep, job, killAfterMs);
}

interface Interaction<T> {
  program: T;
  interactor: T;
}

type Talk = Interaction<ProgramRun> & { transcript: Transcript };

async function interactOnce(control: Control, copies: Interaction<Copy>, job: ProgramJob, files: ProgramJob['files'] & object, killAfterMs: number): Promise<Talk> {
  const toInteractor = createPipe();
  const toProgram = createPipe();
  const log = createTranscript();
  const p = startProgram(copies.program, job, { stdin: toProgram, stdout: toInteractor, log, side: 'program' }, killAfterMs);
  const i = startProgram(copies.interactor, { ...job, args: Object.keys(files), files }, { stdin: toInteractor, stdout: toProgram, log, side: 'interactor' }, killAfterMs);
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

export async function interact(control: Control, programs: Interaction<Executable>, job: ProgramJob, files: ProgramJob['files'] & object, killAfterMs: number): Promise<Talk> {
  let copies = { program: programs.program.plain, interactor: programs.interactor.plain };
  for (;;) {
    const ran = await interactOnce(control, copies, job, files, killAfterMs);
    const next = (side: keyof typeof copies) => (overflowed(ran[side]) && switchesStacks ? programs[side].deep : copies[side]);
    const deeper = { program: next('program'), interactor: next('interactor') };
    if (deeper.program === copies.program && deeper.interactor === copies.interactor) return ran;
    if (control.cancelled) return { ...ran, program: { ...ran.program, error: 'cancelled' } };
    copies = deeper;
  }
}
