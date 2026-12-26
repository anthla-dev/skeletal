import type { Statement } from '../engine/contract';
import { INTERACTOR, hasFile } from './files';
import { LIMITS, clamp } from './limits';
import { newCaseId, type Problem } from './problem';

const seconds = (ms: number) => `${ms / 1000} s`;

export function toProblem(statement: Statement, base: Problem): { problem: Problem; notes: string[] } {
  const { name, checker, eps, ioFiles, samples } = statement;
  const timeLimitMs = clamp(statement.timeLimitMs ?? base.timeLimitMs, LIMITS.minTimeMs, LIMITS.maxTimeMs);
  const memoryLimitMb = clamp(statement.memoryLimitMb ?? base.memoryLimitMb, LIMITS.minMemoryMb, LIMITS.maxMemoryMb);
  const kept = samples.slice(0, LIMITS.maxCases);
  const cut = (text: string) => text.slice(0, LIMITS.caseChars);
  const isCut = kept.some(({ input, expected }) => input.length > LIMITS.caseChars || expected.length > LIMITS.caseChars);
  const notes = [
    statement.timeLimitMs !== null && statement.timeLimitMs !== timeLimitMs && `The time limit is ${seconds(statement.timeLimitMs)} there and ${seconds(timeLimitMs)} here, because Skeletal allows ${seconds(LIMITS.minTimeMs)} to ${seconds(LIMITS.maxTimeMs)}.`,
    statement.memoryLimitMb !== null && statement.memoryLimitMb !== memoryLimitMb && `The memory limit is ${statement.memoryLimitMb} MB there and ${memoryLimitMb} MB here, because Skeletal allows ${LIMITS.minMemoryMb} to ${LIMITS.maxMemoryMb} MB.`,
    ioFiles.length > 0 && `There, programs use ${ioFiles.join(' and ')}. Here they read standard input and write standard output.`,
    checker === 'interactive' && !hasFile(base.files, INTERACTOR) && `It is interactive, so Run needs your own ${INTERACTOR}. Settings can make one to start from, below Compare output.`,
    !samples.length && 'It has no samples, so there is one empty case.',
    samples.length > kept.length && `Only the first ${kept.length} of its ${samples.length} samples fit.`,
    isCut && 'A sample was too long, so its end is missing.',
  ].filter((note) => typeof note === 'string');
  const problem: Problem = {
    ...base,
    name: name.slice(0, LIMITS.nameChars),
    timeLimitMs,
    memoryLimitMb,
    ...(checker && { checker }),
    ...(eps && { eps }),
    tests: kept.length ? kept.map(({ input, expected }) => ({ id: newCaseId(), input: cut(input), expected: cut(expected) })) : base.tests,
  };
  return { problem, notes };
}
