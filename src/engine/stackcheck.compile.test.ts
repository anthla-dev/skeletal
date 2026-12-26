import { describe, expect, it } from 'vitest';
import { buildProgram } from '../core/toolchain.test-support';
import { run as runModule } from '../workers/program.test-support';
import { checkStack } from './code';

const build = (source: string) => buildProgram(source, 'c++23', 64);

const run = async (wasm: Uint8Array, input: string) => runModule(await WebAssembly.compile(wasm as BufferSource), input);

const DEEP = `#include <bits/stdc++.h>
char *volatile sink;
int deep(int d) { char buf[65536]; sink = buf; buf[0] = (char)d; if (d == 0) return 1; int r = deep(d - 1); buf[1] = (char)r; return buf[1] + 1; }
int main() { int n; std::cin >> n; std::cout << deep(n) << "\\n"; }`;
const LOCAL = `#include <bits/stdc++.h>
int main() { int n; std::cin >> n; volatile int a[MB_INTS]; for (int i = 0; i < MB_INTS; i += 4096) a[i] = i; std::cout << a[n] << "\\n"; }`;

describe('stack overflow check', () => {
  it('rejects input that is not a module', () => {
    expect(checkStack(new Uint8Array([1, 2, 3]))).toBeNull();
  });

  it('turns stack overflow into a trap of its own and leaves normal runs alone', async () => {
    const plain = await build(DEEP);
    const checked = checkStack(plain);
    expect(checked).not.toBeNull();
    expect(await run(checked!, '300\n')).toMatchObject({ stdout: '45\n', trap: null });
    expect((await run(checked!, '2000\n')).trap?.kind).toBe('STACK_OVERFLOW');
    expect((await run(plain, '2000\n')).trap?.kind).toBe('SIGSEGV');
  }, 120_000);

  it('handles a large local array in main', async () => {
    const fits = checkStack(await build(LOCAL.replaceAll('MB_INTS', '10000000')))!;
    expect(await run(fits, '8192\n')).toMatchObject({ stdout: '8192\n', trap: null });
    const tooBig = checkStack(await build(LOCAL.replaceAll('MB_INTS', '20000000')))!;
    expect((await run(tooBig, '8192\n')).trap?.kind).toBe('STACK_OVERFLOW');
  }, 120_000);
});
