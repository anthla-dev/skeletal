import { SOURCE } from '../core/files';
import { codeOf } from '../core/includes';
import { TOOLS_CACHE } from '../core/kept-files';
import type { Problem } from '../core/problem';
import { clangArgs } from '../core/toolchain';
import { compile, filesFor, isLoaded } from './compiler';

const LONGEST_WAIT_MS = 2000;

async function areKept(files: string[]): Promise<boolean> {
  try {
    const tools = await caches.open(TOOLS_CACHE);
    for (const file of files) if (!(await tools.match(file))) return false;
    return true;
  } catch {
    return false;
  }
}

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
  if (!(await areKept(filesFor(codeOf(current())))) || isLoaded()) return;
  const { source, files, std, memoryLimitMb } = current();
  await compile(source, clangArgs(memoryLimitMb, std), SOURCE, files).result;
}
