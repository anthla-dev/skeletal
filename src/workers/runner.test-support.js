import { readFileSync } from 'node:fs';
import { startRunner } from './runner.js';

const TRACED_CALLS = 100;
const MANY_BYTES = 2 ** 26;

const JOB = {
  args: [], fileNames: [], outputLimit: MANY_BYTES, keepStdout: MANY_BYTES, hasExpected: false, checker: 'tokens', eps: 0, side: null,
  sources: ['main.cpp'], isDeep: false, willGoDeeper: false, sampling: null,
};

const runner = new WebAssembly.Module(readFileSync('src/engine/runner.wasm'));

Error.stackTraceLimit = TRACED_CALLS;

export async function run(linked, input, job = {}, module = null) {
  const told = [];
  const obey = startRunner(runner, (message) => told.push(message));
  await obey({ module, memories: [linked.slice().buffer], letters: [JSON.stringify({ ...JOB, ...job }), input, ''] });
  const said = told.filter((message) => 'said' in message).map((message) => JSON.parse(message.said));
  const [stdout, stderr] = told.at(-1).enclosed.map((bytes) => new TextDecoder().decode(bytes));
  return { ...said.at(-1), stdout, stderr, said, module: told.find((message) => 'module' in message)?.module ?? module };
}
