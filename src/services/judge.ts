import { withoutColors } from '../core/ansi';
import { classify, slowness } from '../core/classify';
import { decisionOf } from '../core/decision';
import { parseDiagnostics } from '../core/diagnostics';
import { CHECKER, INTERACTOR, SOURCE, fileText } from '../core/files';
import { LIMITS, MB, clamp, killAfterMs, programMemoryKb, stackMb } from '../core/limits';
import type { Problem, TestCase } from '../core/problem';
import type { CaseResult, RunEvent, RunSummary } from '../core/run';
import { clangArgs } from '../core/toolchain';
import { isAccepted, isFailure, overallVerdict, type Verdict } from '../core/verdicts';
import { compile, compileFile } from './compiler';
import { Stopped, cancel, newControl, type Control } from './control';
import { plainJob, startInteraction, startProgram, type ProgramRun } from './runner';

type RunRequest = Pick<Problem, 'std' | 'source' | 'tests' | 'timeLimitMs' | 'memoryLimitMb' | 'checker' | 'eps' | 'files'>;

export interface RunHandle {
  cancel: () => void;
}

const SEND_STDOUT = 256 * 1024;
const JUDGE_MESSAGE_CHARS = 2000;
const COMPILE_LOG_CHARS = 256 * 1024;
const PRIME_MS = 100;
const SETTLE_MS = 150;
const PRIME_OUTPUT_BYTES = 1024 * 1024;
const WARM_PROGRAMS = 4;

const warmPrograms = new Map<string, WebAssembly.Module>();

const asFile = (contents: string) => {
  const text = contents.replace(/\r\n/g, '\n');
  return new TextEncoder().encode(text && !text.endsWith('\n') ? `${text}\n` : text);
};

const judgeFiles = (test: Pick<TestCase, 'input' | 'expected'>, output: Uint8Array = new Uint8Array(0)) =>
  ({ 'input.txt': asFile(test.input), 'output.txt': output, 'answer.txt': asFile(test.expected ?? '') });

function runCase(control: Control, module: WebAssembly.Module, request: RunRequest, test: TestCase, stopAfterMs: number | null = null): Promise<ProgramRun> {
  const program = startProgram(plainJob({
    module,
    input: asFile(test.input),
    outputLimit: stopAfterMs === null ? LIMITS.outputBytes : PRIME_OUTPUT_BYTES,
    keepStdout: stopAfterMs === null && request.checker === 'custom' ? LIMITS.outputBytes : SEND_STDOUT,
    expected: stopAfterMs === null && request.checker !== 'custom' ? test.expected : null,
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
  const files = judgeFiles(test);
  const run = startInteraction(
    plainJob({ ...job, module }),
    plainJob({ ...job, module: interactor, args: Object.keys(files), files }),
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

export function runChecker(control: Control, checker: WebAssembly.Module, request: Pick<RunRequest, 'checker' | 'eps'>, test: Pick<TestCase, 'input' | 'expected'>, output: Uint8Array): Promise<ProgramRun> {
  const files = judgeFiles(test, output);
  const program = startProgram(plainJob({
    module: checker,
    input: new Uint8Array(0),
    args: Object.keys(files),
    files,
    outputLimit: LIMITS.outputBytes,
    keepStdout: SEND_STDOUT,
    expected: null,
    checker: request.checker,
    eps: request.eps,
  }), { killAfterMs: killAfterMs(LIMITS.maxTimeMs), stopAfterMs: null });
  control.abort = () => program.stop({ error: 'cancelled' });
  return program.done.finally(() => {
    control.abort = null;
  });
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

const accepted = (slow: string | null, message: string | null) => (slow ? judged('SLOW', slow, message) : judged('AC', '', message));

function checkedVerdict(raw: ProgramRun, failed: ReturnType<typeof classify>, slow: string | null, test: TestCase): Judged {
  if (failed) return judged(failed.verdict, failed.reason);
  if (test.expected === null) return judged('RAN', `no expected output to compare against${slow ? `; ${slow}` : ''}`);
  if (!raw.check) return judged('IE', 'the output was not compared');
  return raw.check.ok ? accepted(slow, raw.check.message) : { ...judged('WA', '', raw.check.message), diff: raw.diff };
}

export function judgeVerdict(name: 'interactor' | 'checker', judge: ProgramRun, slow: string | null): Judged {
  const said = new TextDecoder().decode(name === 'checker' && !judge.stderr.length ? judge.stdout : judge.stderr);
  const message = withoutColors(said).trim().slice(0, JUDGE_MESSAGE_CHARS) || null;
  if (judge.error === 'cancelled') return judged('SKIP', 'cancelled');
  if (judge.error) return judged('IE', `the ${name} failed: ${judge.error}`, message);
  if (judge.timedOut) return judged('IE', `the ${name} ran past the time limit`, message);
  if (judge.trap) return judged('IE', `the ${name} crashed: ${judge.trap.message}`, message);
  switch (decisionOf(judge.exit)) {
    case 'accepted': return accepted(slow, message);
    case 'rejected': return judged('WA', `the ${name} rejected the answer (exit code ${judge.exit})`, message);
    case 'partial': return judged('WA', `the ${name} gave the answer only a part of the points (exit code ${judge.exit})`, message);
    case 'failed': return judged('IE', `the ${name} exited with code ${judge.exit}`, message);
  }
}

function interactiveVerdict(raw: ProgramRun, judge: ProgramRun, failed: ReturnType<typeof classify>, slow: string | null): Judged {
  if (raw.stuck || judge.stuck) {
    return judged('ILE', 'your program and the interactor were both waiting for the other; flush after each line you print (endl or fflush(stdout))');
  }
  const verdict = judgeVerdict('interactor', judge, slow);
  const cameFirst = verdict.verdict === 'WA' && judge.endedAt <= raw.endedAt;
  return failed && !cameFirst ? judged(failed.verdict, failed.reason) : verdict;
}

interface Helpers {
  interactor: WebAssembly.Module | null;
  checker: WebAssembly.Module | null;
}

async function judgeCase(control: Control, module: WebAssembly.Module, { interactor, checker }: Helpers, request: RunRequest, test: TestCase): Promise<CaseResult> {
  const { program: raw, judge } = interactor
    ? await interact(control, module, interactor, request, test)
    : { program: await runCase(control, module, request, test), judge: null };
  const decoder = new TextDecoder();
  const stdout = decoder.decode(raw.stdout.subarray(0, SEND_STDOUT));
  const stderr = decoder.decode(raw.stderr);
  const memoryKb = programMemoryKb(raw.memoryBytes, request.memoryLimitMb);
  const failed = classify({ ...raw, memoryKb, stderr }, request.timeLimitMs, request.memoryLimitMb);
  const slow = slowness(raw.wallMs, request.timeLimitMs);
  const { verdict, reason, checkMessage, diff } = judge ? interactiveVerdict(raw, judge, failed, slow)
    : checker && !failed ? judgeVerdict('checker', await runChecker(control, checker, request, test, raw.stdout), slow)
      : checkedVerdict(raw, failed, slow, test);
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

type HelperRequest = Pick<Problem, 'std' | 'source' | 'files' | 'memoryLimitMb' | 'checker'>;

export async function compileHelpers(control: Control, request: HelperRequest): Promise<Helpers> {
  const helper = async (name: string, what: string, problem: HelperRequest) => {
    const source = fileText(request.files, name);
    if (source === undefined) throw new Error(`${what} needs a file named ${name}; make it with + beside the editor tabs`);
    return compileFile(control, name, source, problem);
  };
  return {
    interactor: request.checker === 'interactive' ? await helper(INTERACTOR, 'an interactive problem', request) : null,
    checker: request.checker === 'custom' ? await helper(CHECKER, 'a problem with many right answers', { ...request, memoryLimitMb: LIMITS.maxMemoryMb }) : null,
  };
}

const skipped = (test: TestCase, reason: string): CaseResult => ({ id: test.id, verdict: 'SKIP', reason });

const summarize = (results: CaseResult[]): RunSummary => ({
  verdict: overallVerdict(results.map((r) => r.verdict)),
  passed: results.filter((r) => isAccepted(r.verdict)).length,
  total: results.length,
  maxTimeMs: Math.max(0, ...results.map((r) => r.timeMs ?? 0)),
  maxMemoryKb: Math.max(0, ...results.map((r) => r.memoryKb ?? 0)),
  firstFailed: results.find((r) => isFailure(r.verdict))?.id ?? null,
});

async function execute(control: Control, request: RunRequest, emit: (event: RunEvent) => void) {
  const results: CaseResult[] = [];
  const record = (result: CaseResult) => {
    results.push(result);
    emit({ type: 'caseFinished', result });
  };
  const finish = () => emit({ type: 'finished', summary: summarize(results) });
  try {
    if (!request.tests.length) throw new Error('no test cases');
    if (request.tests.length > LIMITS.maxCases) throw new Error(`at most ${LIMITS.maxCases} cases per run`);
    const job = compile(request.source, clangArgs(request.memoryLimitMb, request.std), SOURCE, request.files);
    control.abort = job.cancel;
    const compiled = await job.result;
    control.abort = null;
    if (control.cancelled) throw new Stopped();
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
        diagnostics: parseDiagnostics(output, request.files),
      },
    });
    if (tooBig) {
      const needMb = Math.ceil(Number(tooBig[1]) / MB) - stackMb(request.memoryLimitMb);
      const reason = `global and static data need about ${needMb} MB, more than the ${request.memoryLimitMb} MB limit (large global arrays)`;
      for (const test of request.tests) {
        emit({ type: 'caseStarted', id: test.id });
        record({ id: test.id, verdict: 'MLE', reason, timeMs: 0, memoryKb: needMb * 1024 });
      }
      return finish();
    }
    if (!compiled.ok || !compiled.wasm) {
      emit({ type: 'finished', summary: { verdict: 'CE', passed: 0, total: request.tests.length, maxTimeMs: 0, maxMemoryKb: 0, firstFailed: null } });
      return;
    }
    const helpers = await compileHelpers(control, request);
    const startedAt = performance.now();
    const [first] = request.tests;
    if (first) emit({ type: 'caseStarted', id: first.id });
    const module = helpers.interactor ? await WebAssembly.compile(compiled.wasm as BufferSource) : await warmUp(control, compiled.key, compiled.wasm, request);
    for (const test of request.tests) {
      if (control.cancelled) record(skipped(test, 'cancelled'));
      else if (performance.now() - startedAt > LIMITS.runBudgetMs) {
        record(skipped(test, `not run: a run stops starting new cases after ${LIMITS.runBudgetMs / 60_000} minutes`));
      } else {
        if (test !== first) emit({ type: 'caseStarted', id: test.id });
        record(await judgeCase(control, module, helpers, request, test));
      }
    }
    finish();
  } catch (e) {
    if (e instanceof Stopped) {
      for (const test of request.tests) record(skipped(test, 'cancelled'));
      return finish();
    }
    emit({ type: 'failed', message: `${(e as Error).name}: ${(e as Error).message}` });
  }
}

export function startRun(request: RunRequest, onEvent: (event: RunEvent) => void): RunHandle {
  const control = newControl();
  void execute(control, {
    ...request,
    timeLimitMs: clamp(request.timeLimitMs, LIMITS.minTimeMs, LIMITS.maxTimeMs),
    memoryLimitMb: clamp(request.memoryLimitMb, LIMITS.minMemoryMb, LIMITS.maxMemoryMb),
    tests: request.tests.map((t) => ({ ...t, expected: t.expected?.trim() ? t.expected : null })),
  }, onEvent);
  return { cancel: () => cancel(control) };
}
