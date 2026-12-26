import type { Program } from '../core/protocol';
import { deepen } from '../engine/code';

export interface Executable {
  linked: Uint8Array;
  module: WebAssembly.Module;
  deep: () => Promise<WebAssembly.Module | null>;
}

const switchesStacks = 'promising' in WebAssembly;

const compile = (wasm: Uint8Array) => WebAssembly.compile(wasm as BufferSource);

export async function load({ linked, wasm }: Program): Promise<Executable> {
  let deep: Promise<WebAssembly.Module | null> | null = null;
  const rewritten = async () => {
    const bytes = switchesStacks ? deepen(wasm) : null;
    return bytes && compile(bytes);
  };
  return { linked, module: await compile(wasm), deep: () => (deep ??= rewritten()) };
}
