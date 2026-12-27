import { runsExceptions } from '../core/exceptions';
import { SOURCE } from '../core/files';
import { readCode, type Code } from '../core/includes';
import { onceThere } from '../core/once-there.js';
import type { Problem } from '../core/problem';
import { readLog } from '../engine/code';
import type { Order } from '../engine/contract';
import { Stopped, cancel, newControl, pause, type Control } from './control';
import { prepareWorker } from './run-worker.js';
import { executable, type Executable } from './runner';

interface Built {
  ok: boolean;
  log: string;
  ms: number;
  reason: string | null;
}

interface Compiled extends Built {
  program: Executable | null;
  cached: boolean;
}

interface CompileJob {
  result: Promise<Compiled>;
  cancel: () => void;
}

interface CheckJob {
  result: Promise<Compiled | null>;
  cancel: () => void;
}

interface Request {
  order: Order;
  onlyIfKept?: boolean;
}

type Message =
  | { clang: WebAssembly.Module }
  | { id: number; isQuick: boolean }
  | { id: number; built: Built & { linked: SharedArrayBuffer | null } };

const TIMEOUT_MS = 60_000;
const TOO_OLD = 'this browser is too old for try, catch and throw; Chrome 137, Firefox 131 and Safari 18.4 can run them';
const NOT_LOADED = 'couldn’t load the compiler. Check your connection, then try again.';
const CACHED_PROGRAMS = 16;

let worker: Worker | null = null;
let clang: WebAssembly.Module | null = null;
let nextId = 0;
let queue: Promise<unknown> = Promise.resolve();
let builds = 0;
let checking: { control: Control; isSlow: boolean } | null = null;
const programs = new Map<string, { program: Executable; log: string }>();

export const isLoaded = () => worker !== null;

const failure = (reason: string, ms = 0): Compiled => ({ ok: false, program: null, log: '', ms, reason, cached: false });

function startWorker(): Worker {
  const started = new Worker(new URL('../workers/compile.worker.js', import.meta.url), { type: 'module' });
  started.addEventListener('message', ({ data }: MessageEvent<Message>) => {
    if ('clang' in data) ({ clang } = data);
  });
  if (clang) started.postMessage(clang);
  return started;
}

async function sha256(text: string) {
  const buf = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(text));
  return [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, '0')).join('');
}

function build(control: Control, request: Request, starts = (_isQuick: boolean) => {}): Promise<Compiled> {
  if (control.cancelled) return Promise.resolve(failure('cancelled'));
  const w = (worker ??= startWorker());
  const id = ++nextId;
  return new Promise<Compiled>((resolve) => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    const done = (result: Compiled) => {
      clearTimeout(timer);
      w.removeEventListener('message', onMessage);
      w.removeEventListener('error', onError);
      control.abort = null;
      if (!result.ok && result.reason) {
        if (worker === w) worker = null;
        w.terminate();
      }
      resolve(result);
    };
    let hasAnswered = false;
    const onMessage = ({ data }: MessageEvent<Message>) => {
      hasAnswered = true;
      if (!('id' in data) || data.id !== id) return;
      if ('built' in data) {
        const { linked, ...built } = data.built;
        done({ ...built, program: linked && executable(linked), cached: false });
      } else {
        timer = setTimeout(() => done(failure(`compiling took longer than ${TIMEOUT_MS / 1000} s`, TIMEOUT_MS)), TIMEOUT_MS);
        starts(data.isQuick);
      }
    };
    const onError = (e: ErrorEvent) => done(failure(e.message || (hasAnswered ? 'the compiler worker crashed' : NOT_LOADED)));
    control.abort = () => done(failure('cancelled'));
    w.addEventListener('message', onMessage);
    w.addEventListener('error', onError);
    w.postMessage({ id, ...request });
  });
}

async function compileNow(control: Control, request: Request): Promise<Compiled> {
  if (control.cancelled) return failure('cancelled');
  const key = await sha256(JSON.stringify(request.order));
  const hit = programs.get(key);
  if (hit && !control.cancelled) return { ok: true, ...hit, ms: 0, reason: null, cached: true };
  const result: Compiled = await onceThere(
    () => build(control, request),
    ({ reason }: Compiled) => reason !== NOT_LOADED || !navigator.onLine,
    (ms: number) => pause(ms, control),
  );
  if (result.ok && result.program) {
    programs.set(key, { program: result.program, log: result.log });
    if (programs.size > CACHED_PROGRAMS) programs.delete(programs.keys().next().value!);
  }
  return result;
}

async function checkNow(control: Control, since: number, order: Order): Promise<Compiled | null> {
  if (control.cancelled || since !== builds) return null;
  const current = { control, isSlow: false };
  checking = current;
  const result = await build(control, { order }, (isQuick) => {
    current.isSlow = !isQuick;
    if (current.isSlow && since !== builds) cancel(control);
  });
  checking = null;
  return control.cancelled ? null : result;
}

export function check(code: Code): CheckJob {
  const control = newControl();
  const since = builds;
  const result = queue.then(() => checkNow(control, since, { check: { name: SOURCE, ...code } }));
  queue = result.catch(() => undefined);
  return {
    result,
    cancel: () => {
      control.cancelled = true;
    },
  };
}

export function compile(
  { source, std, files, memoryLimitMb }: Code & Pick<Problem, 'memoryLimitMb'>,
  { name = SOURCE, onlyIfKept = false }: { name?: string; onlyIfKept?: boolean } = {},
): CompileJob {
  const control = newControl();
  builds++;
  if (checking?.isSlow) cancel(checking.control);
  void prepareWorker();
  const { files: used, usesExceptions } = readCode(source, files);
  const order = { build: { program: { name, source, files: used, std }, memoryLimitMb } };
  const result = queue.then(() => (usesExceptions && !runsExceptions() ? failure(TOO_OLD) : compileNow(control, { order, onlyIfKept })));
  queue = result.catch(() => undefined);
  return { result, cancel: () => cancel(control) };
}

export async function compileFile(control: Control, name: string, source: string, problem: Pick<Problem, 'memoryLimitMb' | 'std' | 'source' | 'files'>): Promise<Executable> {
  const job = compile({ ...problem, source, files: { ...problem.files, [SOURCE]: problem.source } }, { name });
  control.abort = job.cancel;
  const built = await job.result;
  control.abort = null;
  if (control.cancelled) throw new Stopped();
  if (!built.ok || !built.program) {
    const why = readLog(built.log, []).firstError ?? built.reason;
    throw new Error(`${name} did not compile${why ? `: ${why}` : ''}`);
  }
  return built.program;
}
