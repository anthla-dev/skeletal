import { classify } from '../core/classify';
import { BRUTE, CHECKER, GENERATOR, SOURCE, fileText } from '../core/files';
import { LIMITS, MB, clamp, judgedTimeMs, killAfterMs, programMemoryKb } from '../core/limits';
import type { Problem } from '../core/problem';
import { STAGES, type Stage } from '../core/stress-progress';
import type { Verdict } from '../core/verdicts';
import { compileFile } from './compiler';
import { Stopped, cancel, newControl, type Control } from './control';
import type { Executable } from './executable';
import { compileHelpers, judgeVerdict } from './judge';
import { playRounds, type RoundResults } from './rounds';
import { run, type ProgramRun } from './runner';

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

const decoder = new TextDecoder();

const failure = (name: string, ran: ProgramRun, request: StressRequest): string | null => {
  const verdict = classify({ ...ran, memoryKb: programMemoryKb(ran.memoryBytes, request.memoryLimitMb), stderr: decoder.decode(ran.stderr) }, LIMITS.maxTimeMs, request.memoryLimitMb);
  return verdict ? `${name}: ${verdict.reason}` : null;
};

async function build(control: Control, name: string, source: string | undefined, request: StressRequest): Promise<Executable> {
  if (source === undefined) throw new Error(`a stress test needs ${GENERATOR}, ${BRUTE} and ${SOURCE}; ${name} is missing`);
  return compileFile(control, name, source, request);
}

type Programs = Record<Exclude<Stage, 'checker'>, Executable> & { checker: Executable | null };

function judgeRound(round: number, { gen, brute, main, checker }: RoundResults, request: StressRequest): StressEvent {
  if (gen?.trap?.kind === 'OLE') throw new Error(`${GENERATOR} printed more than ${LIMITS.stressInputBytes / MB} MB (run ${round}); keep stress inputs small`);
  const genFailed = gen && failure(GENERATOR, gen, request);
  if (genFailed) throw new Error(`${genFailed} (run ${round})`);
  if (gen && !gen.stdoutBytes && !brute) throw new Error(`${GENERATOR} printed nothing (run ${round}). It should print a random input`);
  const input = gen ? decoder.decode(gen.stdout) : '';
  const bruteFailed = brute && failure(BRUTE, brute, request);
  if (bruteFailed) return { type: 'found', run: round, input, expected: null, verdict: 'IE', reason: bruteFailed };
  if (brute && !brute.stdoutBytes) throw new Error(`${BRUTE} printed nothing (run ${round}), so there is no answer to compare with`);
  if (brute && brute.stdoutBytes > LIMITS.caseChars) throw new Error(`${BRUTE} printed more than a case can hold (run ${round})`);
  const expected = brute ? decoder.decode(brute.stdout) : null;
  const verdict = main && classify({ ...main, memoryKb: programMemoryKb(main.memoryBytes, request.memoryLimitMb), stderr: decoder.decode(main.stderr) }, request.timeLimitMs, request.memoryLimitMb);
  const checked = checker && !verdict ? judgeVerdict('checker', checker, null) : null;
  if (checked?.verdict === 'IE') throw new Error(`${CHECKER} (run ${round}): ${checked.reason}${checked.checkMessage ? `: ${checked.checkMessage}` : ''}`);
  const reason = verdict?.reason ?? checked?.checkMessage ?? checked?.reason ?? main?.check?.message ?? 'the output was not compared';
  return { type: 'found', run: round, input, expected, verdict: verdict?.verdict ?? 'WA', reason };
}

async function stress(control: Control, request: StressRequest, emit: (event: StressEvent) => void) {
  if (request.checker === 'interactive') throw new Error('stress tests compare against brute.cpp, so they don’t work with an interactor');
  emit({ type: 'compiling' });
  const main = await build(control, SOURCE, request.source, request);
  const brute = await build(control, BRUTE, fileText(request.files, BRUTE), request);
  const gen = await build(control, GENERATOR, fileText(request.files, GENERATOR), request);
  const { checker } = await compileHelpers(control, request);
  const programs: Programs = { gen, brute, main, checker };
  const modules = { gen: gen.module, brute: brute.module, main: main.module, checker: checker?.module ?? null };
  const plain = { input: new Uint8Array(0), outputLimit: LIMITS.outputBytes, keepStdout: LIMITS.caseChars, expected: null, checker: request.checker, eps: request.eps };
  const generous = killAfterMs(LIMITS.maxTimeMs);
  const limits = { gen: generous, brute: generous, main: killAfterMs(request.timeLimitMs), checker: generous };
  const to = Math.min(request.runs ?? LIMITS.stressRuns, LIMITS.stressRuns);
  const startedAt = performance.now();
  const spent = () => performance.now() - startedAt;
  let from = 1;
  let input: Uint8Array | null = null;
  for (;;) {
    const job = { programs: modules, from, to, input, budgetMs: LIMITS.stressBudgetMs - spent(), slowAfterMs: judgedTimeMs(request.timeLimitMs), checker: request.checker, eps: request.eps };
    const played = await playRounds(control, job, limits, (runs) => emit({ type: 'progress', runs }));
    if (control.cancelled || played.type === 'cancelled') throw new Stopped();
    if (played.type === 'passed') {
      emit({ type: 'passed', runs: played.round, ms: Math.round(spent()) });
      return;
    }
    const { round, results } = played;
    const stage = STAGES.find((name) => results[name]?.trap?.kind === 'STACK');
    const deep = stage && await programs[stage]?.deep(plain);
    if (stage && deep && modules[stage] !== deep) {
      modules[stage] = deep;
      from = round;
      input = stage === 'gen' ? null : results.gen?.stdout ?? null;
      continue;
    }
    if (results.main && !results.brute && results.gen) results.brute = await run(control, brute, { ...plain, input: results.gen.stdout }, { killAfterMs: generous, stopAfterMs: null });
    if (control.cancelled) throw new Stopped();
    emit(judgeRound(round, results, request));
    return;
  }
}

export function startStress(request: StressRequest, onEvent: (event: StressEvent) => void): StressHandle {
  const control = newControl();
  const limited = {
    ...request,
    timeLimitMs: clamp(request.timeLimitMs, LIMITS.minTimeMs, LIMITS.maxTimeMs),
    memoryLimitMb: clamp(request.memoryLimitMb, LIMITS.minMemoryMb, LIMITS.maxMemoryMb),
  };
  stress(control, limited, onEvent).catch((e: unknown) => {
    onEvent({ type: 'failed', message: e instanceof Stopped ? 'stopped' : (e as Error).message });
  });
  return { cancel: () => cancel(control) };
}
