import { fetchOnceThere, loadOnce } from '../core/once-there.js';
import RUNNER from '../engine/runner.wasm?url';
import { pause } from './control';

const LONGEST_REST_MS = 1000;
const MOST_USE_MS = 20;

const used = new WeakMap();
let resting = [];
let refreshing;

const loadRunner = loadOnce(() => WebAssembly.compileStreaming(fetchOnceThere(fetch, RUNNER, pause)));

function startWorker(runner) {
  const worker = new Worker(new URL('../workers/run.worker.js', import.meta.url), { type: 'module' });
  worker.postMessage(runner);
  return worker;
}

function rest(worker) {
  worker.onmessage = null;
  worker.onerror = () => { resting = resting.filter((other) => other !== worker); };
  resting.push(worker);
}

export async function prepareWorker() {
  const runner = await loadRunner().catch(() => null);
  if (runner && !resting.length) rest(startWorker(runner));
}

export async function takeWorker() {
  const runner = await loadRunner();
  clearTimeout(refreshing);
  return resting.pop() ?? startWorker(runner);
}

function refresh() {
  for (const worker of resting) worker.terminate();
  resting = [];
  void prepareWorker();
}

export function returnWorker(worker, ranMs) {
  const usedMs = (used.get(worker) ?? 0) + ranMs;
  if (usedMs > MOST_USE_MS) {
    worker.terminate();
    return;
  }
  used.set(worker, usedMs);
  rest(worker);
  clearTimeout(refreshing);
  refreshing = setTimeout(refresh, LONGEST_REST_MS);
}
