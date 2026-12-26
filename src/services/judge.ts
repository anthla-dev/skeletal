import { CHECKER, INTERACTOR, SOURCE, fileText } from '../core/files';
import { asFile, judgeFiles } from '../core/judge-files';
import { LIMITS, clamp } from '../core/limits';
import type { Problem, TestCase } from '../core/problem';
import type { Program } from '../core/protocol';
import type { CaseResult, RunEvent, RunSummary } from '../core/run';
import { clangArgs } from '../core/toolchain';
import { isAccepted, isFailure, overallVerdict, type Verdict } from '../core/verdicts';
import { locateCrash, readLog, sample } from '../engine/code';
import type { Place, Share } from '../engine/contract';
import { judgeRun, judgeTooBig } from '../engine/judge';
import { killAfterMs } from '../engine/limits';
import { compile, compileFile } from './compiler';
import { Stopped, cancel, newControl, type Control } from './control';
import { load, type Executable } from './executable';
import { interact, run, type ProgramRun } from './runner';

type RunRequest = Pick<Problem, 'std' | 'source' | 'tests' | 'timeLimitMs' | 'memoryLimitMb' | 'checker' | 'eps' | 'files'>;

export interface RunHandle {
  cancel: () => void;
}

const SEND_STDOUT = 256 * 1024;
const COMPILE_LOG_CHARS = 256 * 1024;
const KEPT_PROGRAMS = 8;
const MOST_SAMPLING_MS = 3000;
const SAMPLING_GRACE_MS = 2000;

const kept = new Map<string, Executable>();

const caseJob = (request: RunRequest, test: TestCase) => ({
  input: asFile(test.input),
  outputLimit: LIMITS.outputBytes,
  keepStdout: request.checker === 'custom' ? LIMITS.outputBytes : SEND_STDOUT,
  expected: request.checker === 'custom' ? null : test.expected,
  checker: request.checker,
  eps: request.eps,
});

const caseTiming = (request: RunRequest) => ({ killAfterMs: killAfterMs(request.timeLimitMs), isMeasured: true });

const helperJob = (request: Pick<RunRequest, 'checker' | 'eps'>) =>
  ({ input: new Uint8Array(0), outputLimit: LIMITS.outputBytes, keepStdout: SEND_STDOUT, expected: null, checker: request.checker, eps: request.eps });

function runChecker(control: Control, checker: Executable, request: Pick<RunRequest, 'checker' | 'eps'>, test: Pick<TestCase, 'input' | 'expected'>, output: Uint8Array): Promise<ProgramRun> {
  const files = judgeFiles(test, output);
  return run(control, checker, { ...helperJob(request), args: Object.keys(files), files }, { killAfterMs: killAfterMs(LIMITS.maxTimeMs), isMeasured: false });
}

async function loadProgram(key: string | null, program: Program): Promise<Executable> {
  const known = key === null ? undefined : kept.get(key);
  if (known) return known;
  const executable = await load(program);
  if (key !== null) {
    kept.set(key, executable);
    if (kept.size > KEPT_PROGRAMS) kept.delete(kept.keys().next().value!);
  }
  return executable;
}

interface Helpers {
  interactor: Executable | null;
  checker: Executable | null;
}

interface Finished {
  executable: Executable | null;
  ran: ProgramRun | null;
}

const STOPPED: readonly Verdict[] = ['RE', 'MLE', 'OLE'];

function crashOf(verdict: Verdict, program: Finished, helper: Finished, files: RunRequest['files']): Place[] {
  const crashed = STOPPED.includes(verdict) ? program : verdict === 'IE' ? helper : null;
  if (!crashed?.executable || !crashed.ran?.trap) return [];
  const places = locateCrash(crashed.executable.linked, crashed.ran.isDeep, crashed.ran.stack, [SOURCE, ...Object.keys(files)]);
  return verdict === 'OLE' ? places.filter(({ exact }) => exact) : places;
}

async function judgeCase(control: Control, program: Executable, { interactor, checker }: Helpers, request: RunRequest, test: TestCase): Promise<CaseResult> {
  const { program: ran, interactor: talked, transcript } = interactor
    ? await interact(control, { program, interactor }, helperJob(request), judgeFiles(test), killAfterMs(request.timeLimitMs))
    : { program: await run(control, program, caseJob(request, test), caseTiming(request)), interactor: null, transcript: null };
  const rules = { timeLimitMs: request.timeLimitMs, memoryLimitMb: request.memoryLimitMb, checker: request.checker, hasExpected: test.expected !== null };
  const shown = { ...ran, stdout: ran.stdout.subarray(0, SEND_STDOUT) };
  let helper = talked;
  let outcome = judgeRun(rules, shown, helper);
  if (!outcome && checker) {
    helper = await runChecker(control, checker, request, test, ran.stdout);
    outcome = judgeRun(rules, shown, helper);
  }
  if (!outcome) throw new Error('the checker did not decide');
  const crash = crashOf(outcome.verdict, { executable: program, ran }, { executable: interactor ?? checker, ran: helper }, request.files);
  return { id: test.id, ...outcome, diff: outcome.verdict === 'WA' ? ran.diff : null, transcript, crash };
}

const TOO_SLOW: readonly Verdict[] = ['TLE', 'SLOW'];

async function hotLinesOf(control: Control, { linked }: Program, request: RunRequest, test: TestCase, wasStopped: boolean): Promise<Share[]> {
  const wasm = sample(linked);
  if (!wasm) return [];
  const forMs = Math.min(2 * request.timeLimitMs, MOST_SAMPLING_MS);
  const sampling = { linked, fileNames: [SOURCE, ...Object.keys(request.files)], fromMs: wasStopped ? forMs / 2 : 0, forMs };
  const job = { ...caseJob(request, test), expected: null, sampling };
  const program = await load({ linked, wasm });
  return control.cancelled ? [] : (await run(control, program, job, { killAfterMs: forMs + SAMPLING_GRACE_MS, isMeasured: true })).hot;
}

type HelperRequest = Pick<Problem, 'std' | 'source' | 'files' | 'memoryLimitMb' | 'checker'>;

export async function askChecker(control: Control, problem: Problem, test: TestCase, output: string): Promise<ProgramRun> {
  const { checker } = await compileHelpers(control, problem);
  if (!checker) throw new Error('the problem has no checker');
  return runChecker(control, checker, problem, test, asFile(output));
}

async function compileHelpers(control: Control, request: HelperRequest): Promise<Helpers> {
  const helper = async (name: string, what: string, problem: HelperRequest) => {
    const source = fileText(request.files, name);
    if (source === undefined) throw new Error(`${what} needs a file named ${name}; Settings can make one, below Compare output`);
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
    const { messages, memoryNeeded } = readLog(output, Object.keys(request.files));
    const tooBig = compiled.ok || memoryNeeded === null ? null : judgeTooBig(memoryNeeded, request.memoryLimitMb);
    emit({
      type: 'compiled',
      result: {
        ok: compiled.ok || !!tooBig,
        cached: compiled.cached,
        timeMs: compiled.ms,
        output,
        reason: tooBig ? null : compiled.reason,
        diagnostics: messages,
      },
    });
    if (tooBig) {
      for (const test of request.tests) {
        emit({ type: 'caseStarted', id: test.id });
        record({ id: test.id, ...tooBig });
      }
      return finish();
    }
    if (!compiled.ok || !compiled.program) {
      emit({ type: 'finished', summary: { verdict: 'CE', passed: 0, total: request.tests.length, maxTimeMs: 0, maxMemoryKb: 0, firstFailed: null } });
      return;
    }
    const helpers = await compileHelpers(control, request);
    const startedAt = performance.now();
    let looksForHotLines = !helpers.interactor;
    const program = await loadProgram(compiled.key, compiled.program);
    for (const test of request.tests) {
      if (control.cancelled) record(skipped(test, 'cancelled'));
      else if (performance.now() - startedAt > LIMITS.runBudgetMs) {
        record(skipped(test, `not run: a run stops starting new cases after ${LIMITS.runBudgetMs / 60_000} minutes`));
      } else {
        emit({ type: 'caseStarted', id: test.id });
        const result = await judgeCase(control, program, helpers, request, test);
        record(result);
        if (looksForHotLines && !control.cancelled && TOO_SLOW.includes(result.verdict)) {
          looksForHotLines = false;
          emit({ type: 'sampling' });
          const hot = await hotLinesOf(control, compiled.program, request, test, result.verdict === 'TLE');
          emit({ type: 'sampled', id: test.id, hot });
        }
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
