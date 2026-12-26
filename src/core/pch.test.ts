import { describe, expect, it } from 'vitest';
import { precompiledFor, withPch } from './pch';
import { checkArgs, clangArgs, withExceptions } from './toolchain';

const STANDARDS = new Set(['c++20', 'c++23']);

describe('precompiledFor', () => {
  it('uses the precompiled header for a run and a check, in both standards', () => {
    for (const std of ['c++20', 'c++23'] as const) {
      expect(precompiledFor(true, clangArgs(256, std), STANDARDS)).toBe(std);
      expect(precompiledFor(true, checkArgs(std), STANDARDS)).toBe(std);
    }
  });

  it('has one of its own for code with exceptions', () => {
    const made = new Set(['c++23', 'c++23 with exceptions']);
    expect(precompiledFor(true, withExceptions(clangArgs(256, 'c++23')), made)).toBe('c++23 with exceptions');
    expect(precompiledFor(true, withExceptions(checkArgs('c++23')), made)).toBe('c++23 with exceptions');
    expect(precompiledFor(true, withExceptions(clangArgs(256, 'c++23')), STANDARDS)).toBeNull();
  });

  it('needs the source to start with the standard headers', () => {
    expect(precompiledFor(false, clangArgs(256, 'c++20'), STANDARDS)).toBeNull();
  });

  it('only offers standards that were precompiled', () => {
    expect(precompiledFor(true, clangArgs(256, 'c++23'), new Set(['c++20']))).toBeNull();
    expect(precompiledFor(true, clangArgs(256, 'c++20'), new Set())).toBeNull();
    expect(precompiledFor(true, ['clang++', 'main.cpp'], STANDARDS)).toBeNull();
  });
});

it('puts the precompiled header right after the source file', () => {
  expect(withPch(['clang++', 'main.cpp', '-o', 'main.wasm'])).toEqual(['clang++', 'main.cpp', '-include-pch', 'bits/stdc++.h.pch', '-o', 'main.wasm']);
});
