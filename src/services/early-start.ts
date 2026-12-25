import { SOURCE } from '../core/files';
import type { Problem } from '../core/problem';
import { clangArgs } from '../core/toolchain';
import { compile, isLoaded } from './compiler';

const FOLDER = `${import.meta.env.BASE_URL}clang/${__CLANG_VERSION__}/`;
const LONGEST_WAIT_MS = 2000;

async function isCached(file: string): Promise<boolean> {
  try {
    const res = await fetch(FOLDER + file, { cache: 'only-if-cached', mode: 'same-origin' });
    await res.body?.cancel();
    return res.ok;
  } catch {
    return false;
  }
}

async function areCached(files: string[]): Promise<boolean> {
  for (const file of files) if (!(await isCached(file))) return false;
  return true;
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
  const headers = __PCH__.files[current().std];
  if (!headers || !(await areCached(['llvm.core.wasm.bin', 'llvm-resources.tar.bin', `${headers}.bin`])) || isLoaded()) return;
  const { source, files, std, memoryLimitMb } = current();
  await compile(source, clangArgs(memoryLimitMb, std), SOURCE, files).result;
}
