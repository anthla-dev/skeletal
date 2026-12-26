import { beforeAll, describe, expect, it } from 'vitest';
import { buildProgram } from '../core/toolchain.test-support';
import { ignored, setupFor } from '../workers/program.test-support';
import { runProgram } from '../workers/program';
import { protect, sample } from './code';
import type { Share } from './contract';

const HEADER = `#pragma once
inline unsigned long long mixed(unsigned long long sum, unsigned x) {
  return (sum * 31 + x) % (x + 1000000007ULL);
}
`;

const SOURCE = `#include <bits/stdc++.h>
#include "mix.h"
using namespace std;

int main() {
    int kind, times;
    cin >> kind >> times;
    vector<unsigned> v(100000);
    for (auto& x : v) x = rand();
    unsigned long long sum = 0;
    while (times--) {
        if (kind == 0)
            for (unsigned x : v)
                sum = mixed(sum, x);
        if (kind == 1) {
            vector<unsigned> copy = v;
            sort(copy.begin(), copy.end());
            sum += copy[times];
        }
        if (kind == 2) {
            memset(v.data(), times, v.size() * sizeof v[0]);
            for (int i = 0; i < 100; i++)
                sum += v[i] * i;
        }
    }
    cout << sum;
}
`;

const FILES = ['main.cpp', 'mix.h'];

describe('the lines that take the time', () => {
  let linked: Uint8Array;
  let copy: WebAssembly.Module;

  beforeAll(async () => {
    Object.assign(Error, { stackTraceLimit: 100 });
    linked = await buildProgram(SOURCE, 'c++23', 64, { 'mix.h': HEADER });
    copy = await WebAssembly.compile(sample(linked)! as BufferSource);
  }, 120_000);

  const run = (module: WebAssembly.Module, input: string, fromMs: number, forMs: number, onHot: (hot: Share[]) => void = () => {}) =>
    runProgram({ ...setupFor(input), module, sampling: { linked, fileNames: FILES, fromMs, forMs } }, { ...ignored, onHot });

  it.each([
    ['arithmetic in a header', '0 300', { file: 'mix.h', line: 3 }],
    ['a function of the library, on the line that calls it', '1 60', { line: 17 }],
    ['a memset, which is one instruction', '2 40000', { line: 21 }],
  ])('are found for %s', async (_, input, place) => {
    const { hot: [first], trap } = await run(copy, input, 0, 60_000);
    expect(trap).toBeNull();
    expect(first).toEqual({ ...place, exact: true, percent: expect.any(Number) });
    expect(first?.percent).toBeGreaterThan(60);
  }, 60_000);

  it('are sent off when the time is up, and the program goes on as if nothing had happened', async () => {
    const plain = await WebAssembly.compile(protect(linked)! as BufferSource);
    const { stdout, exit } = await runProgram({ ...setupFor('0 300'), module: plain }, ignored);
    const sent: Share[][] = [];
    const sampled = await run(copy, '0 300', 25, 50, (hot) => sent.push(hot));
    expect(sent).toHaveLength(1);
    expect(sent[0]?.[0]).toMatchObject({ file: 'mix.h', line: 3 });
    expect({ stdout: sampled.stdout, exit: sampled.exit }).toEqual({ stdout, exit });
  }, 60_000);

  it('are none for a program that ends at once', async () => {
    expect((await run(copy, '3 1', 0, 60_000)).hot).toEqual([]);
  });
});
