import { describe, expect, it } from 'vitest';
import { parseDiagnostics } from '../core/diagnostics';
import { checkArgs, clangArgs } from '../core/toolchain';
import { check, compile } from './compiler';

const BROKEN = `#include <bits/stdc++.h>
using namespace std;
int f(int a) { int unused; return a; }
int main() {
    int x = ;
    cout << f(1) << '\\n';
}`;

const SLOW = `#include <iostream>
#include <regex>
#include <map>
int main() { std::cout << 1 << '\\n'; }`;

const OK = `#include <bits/stdc++.h>
int main() { std::cout << 1 << '\\n'; }`;

const build = (source: string) => compile(source, clangArgs(256, 'c++23')).result;

describe('the compile queue, with the real compiler in this browser', () => {
  it('checks code without building it and finds the same problems a build does', async () => {
    const checked = await check(BROKEN, checkArgs('c++23')).result;
    const built = await build(BROKEN);
    expect(checked?.wasm).toBeNull();
    expect(parseDiagnostics(checked?.log ?? '')).toEqual(parseDiagnostics(built.log));
    expect(parseDiagnostics(checked?.log ?? '').map((d) => [d.line, d.severity])).toEqual([[3, 'warning'], [5, 'error']]);
  });

  it('keeps the warnings of code it has already built', async () => {
    const warns = '#include <bits/stdc++.h>\nint main() { int unused; std::cout << 2; }\n';
    const first = await build(warns);
    const again = await build(warns);
    expect([first.cached, again.cached]).toEqual([false, true]);
    expect(parseDiagnostics(again.log).map((d) => [d.line, d.severity])).toEqual([[2, 'warning']]);
    expect(again.log).toBe(first.log);
  });

  it('stops a slow check for a build, and skips the checks queued behind it', async () => {
    await build(OK);
    const slow = check(SLOW, checkArgs('c++23'));
    const queued = check(`${OK}\n`, checkArgs('c++23'));
    await new Promise((resolve) => setTimeout(resolve, 200));
    const built = await build(`${OK}\n\n`);
    expect(built.ok).toBe(true);
    expect(await slow.result).toBeNull();
    expect(await queued.result).toBeNull();
    expect((await check(SLOW, checkArgs('c++23')).result)?.log).toBe('');
  });

  it('lets a quick check finish before a build instead of restarting the compiler', async () => {
    await build(OK);
    const quick = check(BROKEN, checkArgs('c++23'));
    await new Promise((resolve) => setTimeout(resolve, 20));
    const built = await build(`${OK}\n\n\n`);
    expect(built.ok).toBe(true);
    expect(parseDiagnostics((await quick.result)?.log ?? '')).toHaveLength(2);
  });
});
