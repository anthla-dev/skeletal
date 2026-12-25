import { judgeFiles } from '../core/judge-files';
import { LIMITS } from '../core/limits';
import type { ProgramResult, RunJob, StressJob, StressMessage } from '../core/protocol';
import { progressWriter, type Stage } from '../core/stress-progress';
import { post } from './post';
import { runProgram } from './program';

const send = (message: StressMessage) => post(message);

const decoder = new TextDecoder();
const nothing = new Uint8Array(0);
const ignore = () => {};

const given = (stdout: Uint8Array): ProgramResult => ({ exit: 0, trap: null, wallMs: 0, memoryBytes: 0, stdout, stderr: nothing, stdoutBytes: stdout.length, check: null, diff: null });

const succeeded = ({ exit, trap }: ProgramResult) => trap === null && exit === 0;

self.onmessage = async (e: MessageEvent<StressJob>) => {
  const { programs, from, to, budgetMs, slowAfterMs, checker, eps, progress } = e.data;
  const note = progressWriter(progress);
  const startedAt = performance.now();
  const plain = { args: [], input: nothing, stdin: null, stdout: null, transcript: null, files: {}, outputLimit: LIMITS.outputBytes, keepStdout: LIMITS.caseChars, expected: null, checker, eps };

  async function play(round: number, results: Partial<Record<Stage, ProgramResult>>): Promise<boolean> {
    const run = async (stage: Stage, module: WebAssembly.Module, job: Partial<RunJob>) => {
      note.begin(stage);
      return (results[stage] = await runProgram({ ...plain, module, ...job }, ignore, ignore));
    };
    const known = round === from ? e.data.input : null;
    const made = known ? (results.gen = given(known)) : await run('gen', programs.gen, { args: [String(round)], outputLimit: LIMITS.stressInputBytes, keepStdout: LIMITS.stressInputBytes });
    const isFirst = round === 1;
    if (!succeeded(made) || (isFirst && !made.stdoutBytes)) return false;
    const input = made.stdout;
    note.keepInput(input);
    const truth = await run('brute', programs.brute, { input });
    if (!succeeded(truth) || (isFirst && !truth.stdoutBytes) || truth.stdoutBytes > LIMITS.caseChars) return false;
    const expected = decoder.decode(truth.stdout);
    const tried = await run('main', programs.main, { input, ...(programs.checker ? { keepStdout: LIMITS.outputBytes } : { expected, keepStdout: 0 }) });
    if (!succeeded(tried) || tried.wallMs > slowAfterMs) return false;
    if (!programs.checker) return tried.check?.ok === true;
    const files = judgeFiles({ input: decoder.decode(input), expected }, tried.stdout);
    return succeeded(await run('checker', programs.checker, { args: Object.keys(files), files }));
  }

  let round = from;
  for (; round <= to && performance.now() - startedAt < budgetMs; round++) {
    const results: Partial<Record<Stage, ProgramResult>> = {};
    if (!(await play(round, results))) {
      send({ type: 'stopped', round, results });
      return;
    }
    note.matched(round);
  }
  send({ type: 'passed', round: round - 1 });
};
