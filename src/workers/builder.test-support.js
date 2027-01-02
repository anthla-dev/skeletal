import { readFileSync } from 'node:fs';
import { zstdDecompressSync } from 'node:zlib';
import { CLANG_VERSION, TOOLS } from '../engine/constants.js';
import { openBuilder } from './builder.js';

const PROGRAM = { name: 'main.cpp', files: {}, std: 'c++23' };

const tool = (name) => zstdDecompressSync(readFileSync(`public/clang/${CLANG_VERSION}/${TOOLS[name]}.bin`));

const builder = openBuilder(new WebAssembly.Module(readFileSync('src/engine/builder.wasm')));
const clang = new WebAssembly.Module(tool('llvm.core.wasm'));
const given = new Set();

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
  return builder.build(clang);
}

export const check = (source, program) => obey({ check: { ...PROGRAM, source, ...program } });

export const build = (source, { memoryLimitMb = 256, ...program } = {}) => obey({ build: { program: { ...PROGRAM, source, ...program }, memoryLimitMb } });

export function buildProgram(source, program) {
  const { made, log, reason } = build(source, program);
  if (!made) throw new Error(`compiling failed: ${reason}\n${log}`);
  return made;
}
