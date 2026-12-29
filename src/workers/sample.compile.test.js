import { beforeAll, describe, expect, it } from 'vitest';
import { buildProgram } from '../core/toolchain.test-support';
import { run } from './runner.test-support.js';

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

const ENDLESS_MS = 60_000;

describe('the lines that take the time', () => {
  let linked;

  beforeAll(async () => {
    linked = await buildProgram(SOURCE, 'c++23', 64, { 'mix.h': HEADER });
  }, 120_000);

  const sample = (input, fromMs, forMs) => run(linked, input, { sources: ['main.cpp', 'mix.h'], sampling: { fromMs, forMs } });

  it.each([
    ['arithmetic in a header', '0 300', { file: 'mix.h', line: 3, to: 3 }],
    ['a function of the library, on the line that calls it', '1 60', { line: 17, to: 17 }],
    ['a memset, which is one instruction', '2 40000', { line: 21, to: 21 }],
  ])('are found for %s', async (_, input, span) => {
    const { hot, trap } = await sample(input, 0, ENDLESS_MS);
    expect(trap).toBeNull();
    expect(hot).toEqual([{ ...span, exact: true }]);
  }, 60_000);

  it('are sent off when the time is up, and the program goes on as if nothing had happened', async () => {
    const plain = await run(linked, '0 300');
    const sampled = await sample('0 300', 25, 50);
    expect(sampled.said.map(({ type }) => type)).toEqual(['started', 'sampled', 'finished', 'result']);
    expect(sampled.said[1].hot).toEqual([{ file: 'mix.h', line: 3, to: 3, exact: true }]);
    expect([sampled.stdout, sampled.exit]).toEqual([plain.stdout, plain.exit]);
  }, 60_000);

  it('are none for a program that ends at once', async () => {
    expect((await sample('3 1', 0, ENDLESS_MS)).hot).toEqual([]);
  });
});
