import { fetchOnceThere, loadOnce } from '../core/once-there.js';
import RUNNER from '../engine/runner.wasm?url';

const STARTS = {
  clangd: () => new Worker(new URL('../workers/clangd.worker.js', import.meta.url), { type: 'module' }),
  compile: () => new Worker(new URL('../workers/compile.worker.js', import.meta.url), { type: 'module' }),
  run: () => new Worker(new URL('../workers/run.worker.js', import.meta.url), { type: 'module' }),
};

export const startWorker = (name) => STARTS[name]();

const pause = (ms) => new Promise((resolve) => { setTimeout(resolve, ms); });

export const load = async (url) => WebAssembly.compileStreaming(await fetchOnceThere(fetch, url, pause));

export const loadRunner = loadOnce(() => load(RUNNER));
