import ENGINE from '../engine/engine.wasm?url';
import { startEngine } from '../engine/start';

let module: WebAssembly.Module | null = null;

export async function loadEngine() {
  module = await WebAssembly.compileStreaming(fetch(ENGINE));
  startEngine(module);
}

export function engineModule(): WebAssembly.Module {
  if (!module) throw new Error('the engine has not loaded');
  return module;
}
