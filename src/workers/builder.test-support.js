import { readFileSync } from 'node:fs';
import { zstdDecompressSync } from 'node:zlib';
import { CLANG_VERSION, TOOLS } from '../engine/constants.js';
import { openBuilder } from './builder.js';
import { DATA, MAIN, REST, startClang } from './clang.js';

const PROGRAM = { name: 'main.cpp', files: {}, std: 'c++23' };

const file = (name) => `public/clang/${CLANG_VERSION}/${TOOLS[name]}`;
const tool = (name) => zstdDecompressSync(readFileSync(`${file(name)}.bin`));

const builder = openBuilder(new WebAssembly.Module(readFileSync('src/engine/builder.wasm')));
const main = new WebAssembly.Module(readFileSync(file(MAIN)));
const data = new WebAssembly.Module(tool(DATA));
const given = new Set();
let rest = null;
let usedRest = false;

function takeRest() {
  usedRest = true;
  return (rest ??= new WebAssembly.Module(tool(REST)));
}

export function give(names) {
  for (const name of names) {
    if (!given.has(name)) builder.give(name, tool(name));
    given.add(name);
  }
}

export function obey(order, files = {}) {
  for (const [name, text] of Object.entries(files)) builder.give(name, new TextEncoder().encode(text));
  const { tools, header } = builder.open(order);
  give(header ? [...tools, header] : tools);
  usedRest = false;
  return builder.build((imports) => startClang({ main, data, takeRest }, imports));
}

export const check = (source, program) => obey({ check: { ...PROGRAM, source, ...program } });

export const build = (source, { memoryLimitMb = 256, ...program } = {}) => obey({ build: { program: { ...PROGRAM, source, ...program }, memoryLimitMb } });

export function needsRest(source) {
  build(source);
  return usedRest;
}

export function buildProgram(source, program) {
  const { made, log, reason } = build(source, program);
  if (!made) throw new Error(`compiling failed: ${reason}\n${log}`);
  return made;
}
