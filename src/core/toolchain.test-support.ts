import * as yowasp from '@yowasp/clang';
import FAST_IO from '../workers/fast-io.cpp?raw';
import RUNTIME_FLAGS from '../workers/fast-io.flags.json';
import STDCXX_H from '../workers/stdc++.h?raw';
import type { Files } from './files';
import type { Standard } from './problem';
import { PROGRAM, RUNTIME, clangArgs } from './toolchain';

type RunClang = (args: string[], files: Record<string, unknown>, opts: Record<string, unknown>) => Promise<Record<string, unknown>>;

export const { runClang } = yowasp as unknown as { runClang: RunClang };

let runtime: Promise<Uint8Array> | null = null;

export function runtimeObject(): Promise<Uint8Array> {
  runtime ??= runClang(['clang++', 'fast-io.cpp', '-o', RUNTIME, ...RUNTIME_FLAGS], { 'fast-io.cpp': FAST_IO }, { stdout: null, stderr: null })
    .then((out) => out[RUNTIME] as Uint8Array);
  return runtime;
}

export async function compileFiles(source: string, args: string[], included: Files = {}): Promise<{ out: Record<string, unknown> | null; log: string }> {
  let log = '';
  const sink = (b: Uint8Array | null) => { if (b) log += new TextDecoder().decode(b); };
  const files = { ...included, 'main.cpp': source, [RUNTIME]: await runtimeObject(), bits: { 'stdc++.h': STDCXX_H }, bitset: __BITSET_H__ };
  try {
    return { out: await runClang(args, files, { stdout: sink, stderr: sink }), log };
  } catch {
    return { out: null, log };
  }
}

export async function buildProgram(source: string, std: Standard = 'c++23', memoryMb = 256, included: Files = {}): Promise<Uint8Array> {
  const { out, log } = await compileFiles(source, clangArgs(memoryMb, std), included);
  const wasm = out?.[PROGRAM];
  if (!(wasm instanceof Uint8Array)) throw new Error(`compiling failed:\n${log}`);
  return wasm;
}
