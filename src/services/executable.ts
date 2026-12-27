import { deepen } from '../engine/code';

export interface Executable {
  module: WebAssembly.Module;
  deep: () => Promise<WebAssembly.Module | null>;
}

const switchesStacks = 'promising' in WebAssembly;

const compile = (wasm: Uint8Array) => WebAssembly.compile(wasm as BufferSource);

export async function load(wasm: Uint8Array): Promise<Executable> {
  let deep: Promise<WebAssembly.Module | null> | null = null;
  const rewritten = async () => {
    const bytes = switchesStacks ? deepen(wasm) : null;
    return bytes && compile(bytes);
  };
  return { module: await compile(wasm), deep: () => (deep ??= rewritten()) };
}
