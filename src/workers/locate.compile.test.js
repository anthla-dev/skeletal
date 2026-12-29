import { afterEach, beforeAll, describe, expect, it } from 'vitest';
import { buildProgram } from '../core/toolchain.test-support';
import { run } from './runner.test-support.js';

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
}
`;

const FILES = ['main.cpp', 'vector.h'];

describe('the line that crashed', () => {
  let linked;

  beforeAll(async () => {
    linked = await buildProgram(SOURCE, 'c++23', 64, { 'vector.h': HEADER });
  }, 120_000);

  afterEach(() => {
    delete Error.prepareStackTrace;
  });

  const crash = async (input, sources = FILES) => (await run(linked, input, { sources })).crash;

  const pretend = (stack) => {
    Error.prepareStackTrace = (error, calls) => stack(calls.map(String));
  };

  it.each([
    ['a division by zero, and who asked for it', '0 7', [{ line: 6 }, { line: 21 }]],
    ['a failed assert', '1 7', [{ line: 22 }]],
    ['a wild pointer in a header with the name of one of the library’s', '2 7', [{ file: 'vector.h', line: 4 }, { line: 23 }]],
    ['a comparison that std::sort calls', '3 7', [{ line: 25 }, { line: 24 }]],
    ['an allocation that doesn’t fit', '4 7', [{ line: 28 }]],
    ['a stack overflow', '5 7', [{ line: 10 }, { line: 14 }]],
  ])('is found for %s', async (_, input, places) => {
    expect(await crash(input)).toEqual(places.map((place) => ({ ...place, exact: true })));
  });

  it('is only the function in Safari, which leaves out the place in it', async () => {
    let shown = '';
    pretend((calls) => (shown = calls.map((call) => call.replace(/^.*(wasm-function\[\d+\]):0x[0-9a-f]+\)?$/, '1@$1')).join('\n')));
    expect(await crash('0 7')).toEqual([{ line: 17, exact: false }]);
    expect(shown).toContain('1@wasm-function[');
    expect(shown).not.toContain(':0x');
  });

  it('is nothing when the browser says nothing, or the code isn’t ours', async () => {
    expect(await crash('0 7', ['checker.cpp'])).toEqual([]);
    pretend(() => '');
    expect(await crash('0 7')).toEqual([]);
  });

  it('is nothing for a program that ends as it should, whatever its exit code', async () => {
    expect(await crash('6 7')).toEqual([]);
  });
});
