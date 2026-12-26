import type { ProgramSetup } from '../engine/program';
import { runProgram } from './program';

export const setupFor = (input: string): ProgramSetup => ({
  args: [], input: new TextEncoder().encode(input), stdin: null, stdout: null, transcript: null, files: {},
  outputLimit: 2 ** 26, keepStdout: 2 ** 26, expected: null, checker: 'tokens', eps: 0,
});

export const ignored = { onStart: () => {}, onEnd: () => {}, onHot: () => {} };

export async function run(module: WebAssembly.Module, input: string) {
  const { exit, trap, stdout, wallMs, stack } = await runProgram({ ...setupFor(input), module }, ignored);
  return { exit, trap, stdout: new TextDecoder().decode(stdout), wallMs, stack };
}
