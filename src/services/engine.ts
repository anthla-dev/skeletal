import { fetchOnceThere } from '../core/once-there.js';
import ENGINE from '../engine/engine.wasm?url';
import { startEngine } from '../engine/start';
import { pause } from './control';

export async function loadEngine() {
  startEngine(await WebAssembly.compileStreaming(fetchOnceThere(fetch, ENGINE, pause)));
}
