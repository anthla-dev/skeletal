import { runsExceptions } from '../core/exceptions';
import { SOURCE, fileText, type Files } from '../core/files';
import { readCode, type Code } from '../core/includes';
import { onceThere } from '../core/once-there';
import { headersFor, precompiledFor } from '../core/pch';
import type { Problem } from '../core/problem';
import type { CompileOrder, CompilerMessage, CompilerRequest } from '../core/protocol';
import { clangArgs, hasExceptions, quickBuild, withExceptions } from '../core/toolchain';
import { readLog } from '../engine/code';
import { Stopped, cancel, newControl, pause, type Control } from './control';
import { prepareWorker } from './run-worker.js';
import { executable, type Executable } from './runner';

interface Compiled {
  ok: boolean;
  program: Executable | null;
  log: string;
  ms: number;
  reason: string | null;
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

const TIMEOUT_MS = 60_000;
const TOO_OLD = 'this browser is too old for try, catch and throw; Chrome 137, Firefox 131 and Safari 18.4 can run them';
const NOT_LOADED = 'couldn’t load the compiler. Check your connection, then try again.';
const CACHED_PROGRAMS = 16;

let worker: Worker | null = null;
let nextId = 0;
let queue: Promise<unknown> = Promise.resolve();
let builds = 0;
let checking: { control: Control; slow: boolean } | null = null;
const madeHeaders = new Set(Object.keys(__PCH__.files));
const toolchain = { modules: new Map<string, WebAssembly.Module>(), resources: null as ArrayBuffer | null };
const programs = new Map<string, { program: Executable; log: string }>();

export const isLoaded = () => worker !== null;

export function filesFor({ source, std, files }: Code): string[] {
  const { usesExceptions, usesPbDs } = readCode(source, files);
  const needed = [
    'llvm.core.wasm', 'llvm-resources.tar', __PCH__.files[headersFor(std, usesExceptions)],
    ...Object.values(__LIBRARIES__[usesExceptions ? 'exceptions' : 'plain']),
    ...(usesPbDs ? [__HEADERS__['pb_ds.json']] : []),
  ];
  return needed.flatMap((file) => (file ? [`${import.meta.env.BASE_URL}clang/${__CLANG_VERSION__}/${file}`] : []));
}

const failure = (reason: string | null, ms = 0): Compiled => ({ ok: false, program: null, log: '', ms, reason, cached: false });

const send = (w: Worker, message: CompilerRequest) => w.postMessage(message);

function startWorker(): Worker {
  const w = new Worker(new URL('../workers/compile.worker.ts', import.meta.url), { type: 'module' });
  w.addEventListener('message', (e: MessageEvent<CompilerMessage>) => {
    if (e.data.type === 'module') toolchain.modules.set(e.data.url, e.data.module);
    else if (e.data.type === 'resources') toolchain.resources = e.data.bytes;
  });
  send(w, { type: 'init', modules: [...toolchain.modules], resources: toolchain.resources?.slice(0) ?? null });
  return w;
}

function orderFor(source: string, files: Files, args: string[], name: string, onlyCheck: boolean): CompileOrder {
  const code = readCode(source, files);
  const quick = code.usesTestlib && !onlyCheck ? quickBuild(args) : args;
  const flags = code.usesExceptions ? withExceptions(quick) : quick;
  return {
    source,
    files: code.files,
    args: flags,
    name,
    check: onlyCheck,
    needsTestlib: code.usesTestlib && fileText(code.files, 'testlib.h') === undefined,
    needsGccHeaders: code.usesPbDs,
    precompiled: precompiledFor(code.startsWithStandardHeaders, flags, madeHeaders),
  };
}

async function sha256(text: string) {
  const buf = await crypto.subtle.digest('SHA-256', new TextEncoder().encode(text));
  return [...new Uint8Array(buf)].map((b) => b.toString(16).padStart(2, '0')).join('');
}

function buildOnce(control: Control, order: CompileOrder): Promise<Compiled> {
  const w = (worker ??= startWorker());
  const id = ++nextId;
  return new Promise<Compiled>((resolve) => {
    let timer: ReturnType<typeof setTimeout> | undefined;
    const done = (r: Compiled) => {
      clearTimeout(timer);
      w.removeEventListener('message', onMessage);
      w.removeEventListener('error', onError);
      control.abort = null;
      if (!r.ok && r.reason) {
        if (worker === w) worker = null;
        w.terminate();
      }
      resolve(r);
    };
    let hasAnswered = false;
    const onMessage = (e: MessageEvent<CompilerMessage>) => {
      const m = e.data;
      hasAnswered = true;
      if ((m.type !== 'compiling' && m.type !== 'compiled') || m.id !== id) return;
      if (m.type === 'compiling') {
        timer = setTimeout(() => done(failure(`compiling took longer than ${TIMEOUT_MS / 1000} s`, TIMEOUT_MS)), TIMEOUT_MS);
      } else done({ ok: m.ok, program: m.linked && executable(m.linked), log: m.log, ms: m.ms, reason: m.reason, cached: false });
    };
    const onError = (e: ErrorEvent) => done(failure(e.message || (hasAnswered ? 'the compiler worker crashed' : NOT_LOADED)));
    control.abort = () => done(failure('cancelled'));
    w.addEventListener('message', onMessage);
    w.addEventListener('error', onError);
    send(w, { type: 'compile', id, ...order });
  });
}

async function build(control: Control, order: CompileOrder): Promise<Compiled> {
  if (control.cancelled) return failure('cancelled');
  const result = await buildOnce(control, order);
  if (result.ok || order.precompiled === null || !readLog(result.log, []).blamesPrecompiledHeaders) return result;
  return build(control, { ...order, precompiled: null });
}

async function compileNow(control: Control, order: CompileOrder): Promise<Compiled> {
  if (control.cancelled) return failure('cancelled');
  const { name, args, source, files } = order;
  const key = await sha256(JSON.stringify([__CLANG_VERSION__, name, args, source, files]));
  if (control.cancelled) return failure('cancelled');
  const hit = programs.get(key);
  if (hit) return { ok: true, ...hit, ms: 0, reason: null, cached: true };
  const result = await onceThere(
    () => build(control, order),
    ({ reason }) => reason !== NOT_LOADED || !navigator.onLine,
    (ms) => pause(ms, control),
  );
  if (result.ok && result.program) {
    programs.set(key, { program: result.program, log: result.log });
    if (programs.size > CACHED_PROGRAMS) programs.delete(programs.keys().next().value!);
  }
  return result;
}

async function checkNow(control: Control, since: number, order: CompileOrder): Promise<Compiled | null> {
  if (control.cancelled || since !== builds) return null;
  checking = { control, slow: order.precompiled === null };
  const result = await build(control, order);
  checking = null;
  return control.cancelled ? null : result;
}

export function check(source: string, args: string[], files: Files = {}): CheckJob {
  const control: Control = { cancelled: false, abort: null };
  const since = builds;
  const order = orderFor(source, files, args, SOURCE, true);
  const result = queue.then(() => checkNow(control, since, order));
  queue = result.catch(() => undefined);
  return {
    result,
    cancel: () => {
      control.cancelled = true;
    },
  };
}

export function compile(source: string, args: string[], name = SOURCE, files: Files = {}): CompileJob {
  const control = newControl();
  builds++;
  if (checking?.slow) cancel(checking.control);
  void prepareWorker();
  const order = orderFor(source, files, args, name, false);
  const result = queue.then(() => (hasExceptions(order.args) && !runsExceptions() ? failure(TOO_OLD) : compileNow(control, order)));
  queue = result.catch(() => undefined);
  return { result, cancel: () => cancel(control) };
}

export async function compileFile(control: Control, name: string, source: string, problem: Pick<Problem, 'memoryLimitMb' | 'std' | 'source' | 'files'>): Promise<Executable> {
  const job = compile(source, clangArgs(problem.memoryLimitMb, problem.std, name), name, { ...problem.files, [SOURCE]: problem.source });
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
