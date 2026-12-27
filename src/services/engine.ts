import { initSync } from '../engine/page.js';
import PAGE from '../engine/page.wasm?url';
import { load } from './workers.js';

export async function loadEngine() {
  initSync({ module: await load(PAGE) });
}
