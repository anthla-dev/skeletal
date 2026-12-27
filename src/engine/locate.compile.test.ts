import { beforeAll, describe, expect, it } from 'vitest';
import { buildProgram } from '../core/toolchain.test-support';
import { run, setupFor } from '../workers/program.test-support';
import { checkStack, deepen, locateCrash } from './code';
import { HOPS } from './contract';
import { attach, openProgram, systemCalls } from './program';

const HEADER = `#pragma once
struct Tree { int* values; };
__attribute__((noinline)) inline int far(const Tree& tree, int at) {
  return tree.values[at];
}
`;

const SOURCE = `#include <bits/stdc++.h>
#include "vector.h"
using namespace std;

int divide(int a, int b) {
    return a / b;
}

char *volatile sink;
int deep(int d) {
    char buffer[65536];
    sink = buffer;
    buffer[0] = (char)d;
    return deep(d + 1) + sink[1];
}

int down(int n) {
    if (n == 0)
        abort();
    return (down(n - 1) ^ n) + 1;
}

int main() {
    int kind, n;
    cin >> kind >> n;
    vector<int> v(n);
    if (kind == 0) cout << divide(7, n - 7);
    if (kind == 1) assert(n == 3);
    if (kind == 2) cout << far(Tree{(int*)(1u << 31)}, n);
    if (kind == 3) sort(v.begin(), v.end(), [&](int a, int b) {
        return v[a] / b < n;
    });
    if (kind == 4)
        for (vector<int> big;;) big.resize(big.size() * 2 + 1000000);
    if (kind == 5) cout << deep(0);
    if (kind == 6) cout << down(n);
}
`;

const FILES = ['main.cpp', 'vector.h'];

describe('the line that crashed', () => {
  let linked: Uint8Array;
  let checked: Uint8Array;

  beforeAll(async () => {
    linked = await buildProgram(SOURCE, 'c++23', 64, { 'vector.h': HEADER });
    checked = checkStack(linked)!;
  }, 120_000);

  const crash = async (program: Uint8Array, input: string) => (await run(await WebAssembly.compile(program as BufferSource), input)).stack;

  it.each([
    ['a division by zero, and who asked for it', '0 7', [{ line: 6 }, { line: 27 }]],
    ['a failed assert', '1 7', [{ line: 28 }]],
    ['a wild pointer in a header with the name of one of the library’s', '2 7', [{ file: 'vector.h', line: 4 }, { line: 29 }]],
    ['a comparison that std::sort calls', '3 7', [{ line: 31 }, { line: 30 }]],
    ['an allocation that doesn’t fit', '4 7', [{ line: 34 }]],
    ['a stack overflow', '5 7', [{ line: 10 }, { line: 14 }]],
  ])('is found for %s', async (_, input, places) => {
    expect(locateCrash(linked, false, await crash(checked, input), FILES)).toEqual(places.map((place) => ({ ...place, exact: true })));
  });

  it('is found in the copy for deep recursion, where every function has moved', async () => {
    Object.assign(Error, { stackTraceLimit: 100 });
    const module = await WebAssembly.compile(deepen(checked)! as BufferSource);
    const unused = WebAssembly.Module.imports(module).filter((wanted) => wanted.module === HOPS).map(({ name }) => [name, () => 0]);
    openProgram(setupFor('6 9'));
    const { exports } = await WebAssembly.instantiate(module, { wasi_snapshot_preview1: systemCalls(), [HOPS]: Object.fromEntries(unused) });
    attach(exports.memory as WebAssembly.Memory);
    let stack = '';
    try {
      (exports._start as () => void)();
    } catch (error) {
      stack = (error as Error).stack ?? '';
    }
    expect(unused.length).toBeGreaterThan(0);
    expect(locateCrash(linked, true, stack, FILES)).toEqual([{ line: 19, exact: true }, { line: 20, exact: true }, { line: 36, exact: true }]);
  });

  it('is only the function in Safari, which leaves out the place in it', async () => {
    const stack = (await crash(checked, '0 7')).replace(/^.*(wasm-function\[\d+\]):0x[0-9a-f]+\)?$/gm, '1@$1');
    expect(stack).not.toContain(':0x');
    expect(locateCrash(linked, false, stack, FILES)).toEqual([{ line: 23, exact: false }]);
  });

  it('is nothing when the browser says nothing, or the code isn’t ours', async () => {
    expect(locateCrash(linked, false, '', FILES)).toEqual([]);
    expect(locateCrash(linked, false, await crash(checked, '0 7'), ['checker.cpp'])).toEqual([]);
    expect(locateCrash(new Uint8Array([1, 2, 3]), false, await crash(checked, '0 7'), FILES)).toEqual([]);
  });
});
