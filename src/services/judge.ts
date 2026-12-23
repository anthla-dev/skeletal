import { classify } from '../core/classify';
import { parseDiagnostics } from '../core/diagnostics';
import { INTERACTOR, fileText } from '../core/files';
import { LIMITS, MB, clamp, killAfterMs, programMemoryKb, stackMb } from '../core/limits';
import type { Problem, TestCase } from '../core/problem';
import type { CaseResult, RunEvent } from '../core/run';
import { clangArgs } from '../core/toolchain';
import { isFailure, overallVerdict, type Verdict } from '../core/verdicts';
import { compile } from './compiler';
import { plainJob, startInteraction, startProgram, type ProgramRun } from './runner';

type RunRequest = Pick<Problem, 'std' | 'source' | 'tests' | 'timeLimitMs' | 'memoryLimitMb' | 'checker' | 'eps' | 'files'>;

export interface RunHandle {
  cancel: () => void;
}

interface Control {
  cancelled: boolean;
  abort: (() => void) | null;
}

const SEND_STDOUT = 256 * 1024;
const INTERACTOR_MESSAGE_CHARS = 2000;
const COMPILE_LOG_CHARS = 256 * 1024;
const PRIME_MS = 100;
const SETTLE_MS = __PROBE_SETTLE__;
const PRIME_OUTPUT_BYTES = 1024 * 1024;
const WARM_PROGRAMS = 4;

const warmPrograms = new Map<string, WebAssembly.Module>();

const caseInput = (test: TestCase) => {
  const text = test.input.replace(/\r\n/g, '\n');
  return new TextEncoder().encode(text && !text.endsWith('\n') ? `${text}\n` : text);
};

function runCase(control: Control, module: WebAssembly.Module, request: RunRequest, test: TestCase, stopAfterMs: number | null = null): Promise<ProgramRun> {
  const program = startProgram(plainJob({
    module,
    input: caseInput(test),
    outputLimit: stopAfterMs === null ? LIMITS.outputBytes : PRIME_OUTPUT_BYTES,
    keepStdout: SEND_STDOUT,
    expected: stopAfterMs === null ? test.expected : null,
    checker: request.checker,
    eps: request.eps,
  }), { killAfterMs: killAfterMs(request.timeLimitMs), stopAfterMs });
  control.abort = () => program.stop({ error: 'cancelled' });
  return program.done.finally(() => {
    control.abort = null;
  });
}

async function interact(control: Control, module: WebAssembly.Module, interactor: WebAssembly.Module, request: RunRequest, test: TestCase) {
  const job = { input: new Uint8Array(0), outputLimit: LIMITS.outputBytes, keepStdout: SEND_STDOUT, expected: null, checker: request.checker, eps: request.eps };
  const files = { 'input.txt': caseInput(test), 'answer.txt': new TextEncoder().encode(test.expected ?? '') };
  const run = startInteraction(
    plainJob({ ...job, module }),
    plainJob({ ...job, module: interactor, files }),
    { killAfterMs: killAfterMs(request.timeLimitMs), stopAfterMs: null },
  );
  control.abort = () => {
    run.program.stop({ error: 'cancelled' });
    run.interactor.stop({ error: 'cancelled' });
  };
  const [program, judge] = await Promise.all([run.program.done, run.interactor.done]);
  control.abort = null;
  return { program, judge };
}

const tail = (s: string, n: number): [string, boolean] => (s.length <= n ? [s, false] : [`…${s.slice(-n)}`, true]);

const pause = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

async function warmUp(control: Control, key: string | null, wasm: Uint8Array, request: RunRequest): Promise<WebAssembly.Module> {
  const known = key === null ? undefined : warmPrograms.get(key);
  if (known) return known;
  const module = await WebAssembly.compile(wasm as BufferSource);
  const [first] = request.tests;
  if (!first) return module;
  const primed = await runCase(control, module, request, first, PRIME_MS);
  if (control.cancelled || primed.error) return module;
  await pause(SETTLE_MS);
  if (key !== null) {
    warmPrograms.set(key, module);
    if (warmPrograms.size > WARM_PROGRAMS) warmPrograms.delete(warmPrograms.keys().next().value!);
  }
  return module;
}

interface Judged {
  verdict: Verdict;
  reason: string;
  checkMessage: string | null;
  diff: CaseResult['diff'];
}

const judged = (verdict: Verdict, reason: string, checkMessage: string | null = null): Judged => ({ verdict, reason, checkMessage, diff: null });

function checkedVerdict(raw: ProgramRun, failed: ReturnType<typeof classify>, test: TestCase): Judged {
  if (failed) return judged(failed.verdict, failed.reason);
  if (test.expected === null) return judged('RAN', 'no expected output to compare against');
  if (!raw.check) return judged('IE', 'the output was not compared');
  return { ...judged(raw.check.ok ? 'AC' : 'WA', '', raw.check.message), diff: raw.diff };
}

function interactiveVerdict(raw: ProgramRun, judge: ProgramRun, failed: ReturnType<typeof classify>): Judged {
  const message = new TextDecoder().decode(judge.stderr).trim().slice(0, INTERACTOR_MESSAGE_CHARS) || null;
  if (raw.stuck || judge.stuck) {
    return judged('ILE', 'your program and the interactor were both waiting for the other; flush after each line you print (endl or fflush(stdout))');
  }
  const rejected = !judge.error && !judge.timedOut && !judge.trap && (judge.exit === 1 || judge.exit === 2);
  const wrong = judged('WA', `the interactor rejected the answer (exit code ${judge.exit})`, message);
  if (rejected && judge.endedAt <= raw.endedAt) return wrong;
  if (failed) return judged(failed.verdict, failed.reason);
  if (rejected) return wrong;
  if (judge.error === 'cancelled') return judged('SKIP', 'cancelled');
  if (judge.error) return judged('IE', `the interactor failed: ${judge.error}`, message);
  if (judge.timedOut) return judged('IE', 'the interactor ran past the time limit', message);
  if (judge.trap) return judged('IE', `the interactor crashed: ${judge.trap.message}`, message);
  if (judge.exit !== 0) return judged('IE', `the interactor exited with code ${judge.exit}`, message);
  return judged('AC', '', message);
}

async function judgeCase(control: Control, module: WebAssembly.Module, interactor: WebAssembly.Module | null, request: RunRequest, test: TestCase): Promise<CaseResult> {
  const { program: raw, judge } = interactor
    ? await interact(control, module, interactor, request, test)
    : { program: await runCase(control, module, request, test), judge: null };
  const decoder = new TextDecoder();
  const stdout = decoder.decode(raw.stdout);
  const stderr = decoder.decode(raw.stderr);
  const memoryKb = programMemoryKb(raw.memoryBytes, request.memoryLimitMb);
  const failed = classify({ ...raw, memoryKb, stderr }, request.timeLimitMs, request.memoryLimitMb);
  const { verdict, reason, checkMessage, diff } = judge ? interactiveVerdict(raw, judge, failed) : checkedVerdict(raw, failed, test);
  const [shownStderr, stderrTruncated] = tail(stderr, LIMITS.shownStderrChars);
  return {
    id: test.id,
    verdict,
    reason,
    checkMessage,
    timeMs: raw.wallMs,
    memoryKb,
    stdout: stdout.slice(0, LIMITS.shownStdoutChars),
    stdoutBytes: raw.stdoutBytes,
    stdoutTruncated: stdout.length > LIMITS.shownStdoutChars || raw.stdout.length < raw.stdoutBytes,
    stderr: shownStderr,
    stderrTruncated,
    diff,
  };
}

async function compileInteractor(control: Control, request: RunRequest): Promise<WebAssembly.Module> {
  const source = fileText(request.files, INTERACTOR);
  if (source === undefined) throw new Error(`an interactive problem needs a file named ${INTERACTOR}; make it with + beside the editor tabs`);
  const job = compile(source, clangArgs(request.memoryLimitMb, request.std, INTERACTOR), INTERACTOR);
  control.abort = job.cancel;
  const built = await job.result;
  control.abort = null;
  if (control.cancelled) throw new Error('cancelled');
  if (!built.ok || !built.wasm) {
    const first = built.log.split('\n').find((line) => /error:/.test(line));
    throw new Error(`${INTERACTOR} did not compile${first ? `: ${first.trim()}` : built.reason ? `: ${built.reason}` : ''}`);
  }
  return WebAssembly.compile(built.wasm as BufferSource);
}

async function execute(control: Control, request: RunRequest, emit: (event: RunEvent) => void) {
  try {
    if (!request.tests.length) throw new Error('no test cases');
    if (request.tests.length > LIMITS.maxCases) throw new Error(`at most ${LIMITS.maxCases} cases per run`);
    const job = compile(request.source, clangArgs(request.memoryLimitMb, request.std));
    control.abort = job.cancel;
    const compiled = await job.result;
    control.abort = null;
    const output = compiled.log.slice(0, COMPILE_LOG_CHARS);
    const tooBig = !compiled.ok && /maximum memory too small, (\d+) bytes needed/.exec(output);
    emit({
      type: 'compiled',
      result: {
        ok: compiled.ok || !!tooBig,
        cached: compiled.cached,
        timeMs: compiled.ms,
        output,
        reason: tooBig ? null : compiled.reason,
        diagnostics: parseDiagnostics(output),
      },
    });
    if (tooBig) {
      const needMb = Math.ceil(Number(tooBig[1]) / MB) - stackMb(request.memoryLimitMb);
      const reason = `global and static data need about ${needMb} MB, more than the ${request.memoryLimitMb} MB limit (large global arrays)`;
      for (const test of request.tests) {
        emit({ type: 'caseStarted', id: test.id });
        emit({ type: 'caseFinished', result: { id: test.id, verdict: 'MLE', reason, timeMs: 0, memoryKb: needMb * 1024 } });
      }
      emit({
        type: 'finished',
        summary: { verdict: 'MLE', passed: 0, total: request.tests.length, maxTimeMs: 0, maxMemoryKb: needMb * 1024, firstFailed: request.tests[0]?.id ?? null },
      });
      return;
    }
    if (!compiled.ok || !compiled.wasm) {
      emit({ type: 'finished', summary: { verdict: 'CE', passed: 0, total: request.tests.length, maxTimeMs: 0, maxMemoryKb: 0, firstFailed: null } });
      return;
    }
    const interactive = request.checker === 'interactive';
    const interactor = interactive ? await compileInteractor(control, request) : null;
    const results: CaseResult[] = [];
    const startedAt = performance.now();
    const [first] = request.tests;
    if (first) emit({ type: 'caseStarted', id: first.id });
    const module = interactive ? await WebAssembly.compile(compiled.wasm as BufferSource) : await warmUp(control, compiled.key, compiled.wasm, request);
    for (const test of request.tests) {
      let result: CaseResult;
      if (control.cancelled) result = { id: test.id, verdict: 'SKIP', reason: 'cancelled' };
      else if (performance.now() - startedAt > LIMITS.runBudgetMs) {
        result = { id: test.id, verdict: 'SKIP', reason: `not run: a run stops starting new cases after ${LIMITS.runBudgetMs / 60_000} minutes` };
      } else {
        if (test !== first) emit({ type: 'caseStarted', id: test.id });
        result = await judgeCase(control, module, interactor, request, test);
      }
      results.push(result);
      emit({ type: 'caseFinished', result });
    }
    emit({
      type: 'finished',
      summary: {
        verdict: overallVerdict(results.map((r) => r.verdict)),
        passed: results.filter((r) => r.verdict === 'AC').length,
        total: results.length,
        maxTimeMs: Math.max(0, ...results.map((r) => r.timeMs ?? 0)),
        maxMemoryKb: Math.max(0, ...results.map((r) => r.memoryKb ?? 0)),
        firstFailed: results.find((r) => isFailure(r.verdict))?.id ?? null,
      },
    });
  } catch (e) {
    emit({ type: 'failed', message: `${(e as Error).name}: ${(e as Error).message}` });
  }
}

export function startRun(request: RunRequest, onEvent: (event: RunEvent) => void): RunHandle {
  const control: Control = { cancelled: false, abort: null };
  void execute(control, {
    ...request,
    timeLimitMs: clamp(request.timeLimitMs, LIMITS.minTimeMs, LIMITS.maxTimeMs),
    memoryLimitMb: clamp(request.memoryLimitMb, LIMITS.minMemoryMb, LIMITS.maxMemoryMb),
    tests: request.tests.map((t) => ({ ...t, expected: t.expected?.trim() ? t.expected : null })),
  }, onEvent);
  return {
    cancel: () => {
      control.cancelled = true;
      control.abort?.();
    },
  };
}
