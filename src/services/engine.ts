import { fetchOnceThere } from '../core/once-there';
import ENGINE from '../engine/engine.wasm?url';
import { startEngine } from '../engine/start';
import { pause } from './control';

let module: WebAssembly.Module | null = null;

export async function loadEngine() {
  module = await WebAssembly.compileStreaming(fetchOnceThere(fetch, ENGINE, pause));
  startEngine(module);
}

export function engineModule(): WebAssembly.Module {
  if (!module) throw new Error('the engine has not loaded');
  return module;
}
