import { TOOLS_CACHE } from '../engine/contract';
import type { Problem } from '../core/problem';
import { compile, isLoaded } from './compiler';

const LONGEST_WAIT_MS = 2000;

const hasTools = async () => caches.has(TOOLS_CACHE);

const seen = () => new Promise<void>((resolve) => {
  const check = () => {
    if (document.visibilityState !== 'visible') return;
    document.removeEventListener('visibilitychange', check);
    resolve();
  };
  document.addEventListener('visibilitychange', check);
  check();
});

const idle = () => new Promise<void>((resolve) => {
  if ('requestIdleCallback' in window) requestIdleCallback(() => resolve(), { timeout: LONGEST_WAIT_MS });
  else setTimeout(resolve, LONGEST_WAIT_MS);
});

export async function startEarly(current: () => Problem) {
  await seen();
  await idle();
  if (!(await hasTools().catch(() => false)) || isLoaded()) return;
  await compile(current(), { onlyIfKept: true }).result;
}
