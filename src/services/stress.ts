import { classify } from '../core/classify';
import { BRUTE, GENERATOR, SOURCE, fileText } from '../core/files';
import { LIMITS, MB, clamp, killAfterMs, programMemoryKb } from '../core/limits';
import type { Problem } from '../core/problem';
import type { RunJob } from '../core/protocol';
import { clangArgs } from '../core/toolchain';
import type { Verdict } from '../core/verdicts';
import { compile } from './compiler';
import { plainJob, startProgram, type Program, type ProgramRun } from './runner';

type StressRequest = Pick<Problem, 'std' | 'source' | 'files' | 'timeLimitMs' | 'memoryLimitMb' | 'checker' | 'eps'> & { runs?: number };

export type StressEvent =
  | { type: 'compiling' }
  | { type: 'progress'; runs: number }
  | { type: 'found'; run: number; input: string; expected: string | null; verdict: Verdict; reason: string }
  | { type: 'passed'; runs: number; ms: number }
  | { type: 'failed'; message: string };

export interface StressHandle {
  cancel: () => void;
}

interface Control {
  cancelled: boolean;
  stop: (() => void) | null;
}

class Stopped extends Error {}

const decoder = new TextDecoder();

const failure = (name: string, ran: ProgramRun, request: StressRequest): string | null => {
  const verdict = classify({ ...ran, memoryKb: programMemoryKb(ran.memoryBytes, request.memoryLimitMb), stderr: decoder.decode(ran.stderr) }, LIMITS.maxTimeMs, request.memoryLimitMb);
  return verdict ? `${name}: ${verdict.reason}` : null;
};

async function build(control: Control, name: string, source: string | undefined, request: StressRequest): Promise<WebAssembly.Module> {
  if (source === undefined) throw new Error(`a stress test needs ${GENERATOR}, ${BRUTE} and ${SOURCE}; ${name} is missing`);
  const job = compile(source, clangArgs(request.memoryLimitMb, request.std, name), name);
  control.stop = job.cancel;
  const built = await job.result;
  control.stop = null;
  if (control.cancelled) throw new Stopped();
  if (!built.ok || !built.wasm) {
    const first = built.log.split('\n').find((line) => /error:/.test(line));
    throw new Error(`${name} did not compile${first ? `: ${first.trim()}` : built.reason ? `: ${built.reason}` : ''}`);
  }
  return WebAssembly.compile(built.wasm as BufferSource);
}

async function run(control: Control, job: RunJob, killAfter: number): Promise<ProgramRun> {
  if (control.cancelled) throw new Stopped();
  const program: Program = startProgram(job, { killAfterMs: killAfter, stopAfterMs: null });
  control.stop = () => program.stop({ error: 'cancelled' });
  const result = await program.done;
  control.stop = null;
  if (control.cancelled) throw new Stopped();
  return result;
}

async function stress(control: Control, request: StressRequest, emit: (event: StressEvent) => void) {
  if (request.checker === 'interactive') throw new Error('stress tests compare against brute.cpp, so they don’t work with an interactor');
  emit({ type: 'compiling' });
  const main = await build(control, SOURCE, request.source, request);
  const brute = await build(control, BRUTE, fileText(request.files, BRUTE), request);
  const gen = await build(control, GENERATOR, fileText(request.files, GENERATOR), request);
  const base = { input: new Uint8Array(0), outputLimit: LIMITS.outputBytes, keepStdout: LIMITS.caseChars, expected: null, checker: request.checker, eps: request.eps };
  const generous = killAfterMs(LIMITS.maxTimeMs);
  const startedAt = performance.now();
  let runs = 0;
  const most = Math.min(request.runs ?? LIMITS.stressRuns, LIMITS.stressRuns);
  while (runs < most && performance.now() - startedAt < LIMITS.stressBudgetMs) {
    const number = runs + 1;
    const made = await run(control, plainJob({ ...base, module: gen, args: [String(number)], outputLimit: LIMITS.stressInputBytes, keepStdout: LIMITS.stressInputBytes }), generous);
    if (made.trap?.kind === 'OLE') throw new Error(`${GENERATOR} printed more than ${LIMITS.stressInputBytes / MB} MB (run ${number}); keep stress inputs small`);
    const genFailed = failure(GENERATOR, made, request);
    if (genFailed) throw new Error(`${genFailed} (run ${number})`);
    const input = made.stdout;
    const text = decoder.decode(input);
    const truth = await run(control, plainJob({ ...base, module: brute, input }), generous);
    const bruteFailed = failure(BRUTE, truth, request);
    if (bruteFailed) {
      emit({ type: 'found', run: number, input: text, expected: null, verdict: 'IE', reason: bruteFailed });
      return;
    }
    if (truth.stdoutBytes > LIMITS.caseChars) throw new Error(`${BRUTE} printed more than a case can hold (run ${number})`);
    const expected = decoder.decode(truth.stdout);
    const tried = await run(control, plainJob({ ...base, module: main, input, expected, keepStdout: 0 }), killAfterMs(request.timeLimitMs));
    const verdict = classify({ ...tried, memoryKb: programMemoryKb(tried.memoryBytes, request.memoryLimitMb), stderr: decoder.decode(tried.stderr) }, request.timeLimitMs, request.memoryLimitMb);
    if (verdict || !tried.check?.ok) {
      emit({ type: 'found', run: number, input: text, expected, verdict: verdict?.verdict ?? 'WA', reason: verdict?.reason ?? tried.check?.message ?? 'the output was not compared' });
      return;
    }
    runs = number;
    emit({ type: 'progress', runs });
  }
  emit({ type: 'passed', runs, ms: Math.round(performance.now() - startedAt) });
}

export function startStress(request: StressRequest, onEvent: (event: StressEvent) => void): StressHandle {
  const control: Control = { cancelled: false, stop: null };
  const limited = {
    ...request,
    timeLimitMs: clamp(request.timeLimitMs, LIMITS.minTimeMs, LIMITS.maxTimeMs),
    memoryLimitMb: clamp(request.memoryLimitMb, LIMITS.minMemoryMb, LIMITS.maxMemoryMb),
  };
  stress(control, limited, onEvent).catch((e: unknown) => {
    if (e instanceof Stopped) onEvent({ type: 'failed', message: 'stopped' });
    else onEvent({ type: 'failed', message: (e as Error).message });
  });
  return {
    cancel: () => {
      control.cancelled = true;
      control.stop?.();
    },
  };
}
