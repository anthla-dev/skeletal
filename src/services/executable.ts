import { deepen } from '../core/deepen';
import type { ProgramJob } from '../core/protocol';

export interface Executable {
  module: WebAssembly.Module;
  deep: (job: ProgramJob) => Promise<WebAssembly.Module | null>;
}

const switchesStacks = 'promising' in WebAssembly;

const compile = (wasm: Uint8Array, _job: ProgramJob | null) => WebAssembly.compile(wasm as BufferSource);

export async function load(wasm: Uint8Array, prepare = compile): Promise<Executable> {
  let deep: Promise<WebAssembly.Module | null> | null = null;
  const rewritten = async (job: ProgramJob) => {
    const bytes = switchesStacks ? deepen(wasm) : null;
    return bytes && prepare(bytes, job);
  };
  return { module: await prepare(wasm, null), deep: (job) => (deep ??= rewritten(job)) };
}
