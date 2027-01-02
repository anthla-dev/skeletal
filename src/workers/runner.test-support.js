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
  await obey({ text: JSON.stringify({ ...JOB, ...job }), module, memories: [linked.slice().buffer], letters: [input, ''] });
  const said = told.filter(({ text }) => text).map(({ text }) => JSON.parse(text));
  const [stdout, stderr] = told.at(-1).letters.map((bytes) => new TextDecoder().decode(bytes));
  return { ...said.at(-1).report, stdout, stderr, said, module: told.find((message) => message.module)?.module ?? module };
}
