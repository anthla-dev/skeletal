import { describe, expect, it } from 'vitest';
import { isPchError, precompiledFor, startsWithStandardHeaders, withPch } from './pch';
import { checkArgs, clangArgs, withExceptions } from './toolchain';

const STANDARDS = new Set(['c++20', 'c++23']);
const SOLUTION = '#include <bits/stdc++.h>\nusing namespace std;\nint main() {}\n';

describe('startsWithStandardHeaders', () => {
  it('accepts the include after blank lines, comments and a byte order mark', () => {
    expect(startsWithStandardHeaders(SOLUTION)).toBe(true);
    expect(startsWithStandardHeaders('\uFEFF\n\n  // A. Watermelon\n/* author */\n#  include<bits/stdc++.h>\n')).toBe(true);
    expect(startsWithStandardHeaders('#include <bits/stdc++.h> // everything\n')).toBe(true);
  });

  it('accepts testlib.h, which includes the same headers itself', () => {
    expect(startsWithStandardHeaders('#include "testlib.h"\nusing namespace std;\n')).toBe(true);
    expect(startsWithStandardHeaders('// checker\n#include <testlib.h>\n')).toBe(true);
    expect(startsWithStandardHeaders('#include "mytestlib.h"\n')).toBe(false);
  });

  it('accepts pb_ds first, which doesn’t change the standard headers', () => {
    expect(startsWithStandardHeaders('#include <ext/pb_ds/assoc_container.hpp>\n#include <bits/stdc++.h>\n')).toBe(true);
    expect(startsWithStandardHeaders('#include <bits/extc++.h>\n')).toBe(true);
    expect(startsWithStandardHeaders('#include <ext/rope>\n')).toBe(false);
  });

  it('looks past the pragmas that Clang ignores, which many solutions start with', () => {
    expect(startsWithStandardHeaders('#pragma GCC optimize("O3,unroll-loops")\n#pragma GCC target("avx2,popcnt")\n#include <bits/stdc++.h>\n')).toBe(true);
    expect(startsWithStandardHeaders('# pragma comment(linker, "/STACK:256000000")\r\n#include <bits/stdc++.h>\n')).toBe(true);
    expect(startsWithStandardHeaders('#pragma GCC optimize("O3") \\\n#include <bits/stdc++.h>\n')).toBe(false);
    expect(startsWithStandardHeaders('#pragma GCC optimize("O3")')).toBe(false);
  });

  it('refuses anything that could change what the header means', () => {
    expect(startsWithStandardHeaders('#define _GLIBCXX_DEBUG\n#include <bits/stdc++.h>\n')).toBe(false);
    expect(startsWithStandardHeaders('#pragma GCC poison printf\n#include <bits/stdc++.h>\n')).toBe(false);
    expect(startsWithStandardHeaders('#pragma pack(1)\n#include <bits/stdc++.h>\n')).toBe(false);
    expect(startsWithStandardHeaders('#include <iostream>\n#include <bits/stdc++.h>\n')).toBe(false);
    expect(startsWithStandardHeaders('#include "bits/stdc++.h"\n')).toBe(false);
    expect(startsWithStandardHeaders('int x;\n')).toBe(false);
    expect(startsWithStandardHeaders('')).toBe(false);
  });

  it('knows that a backslash at the end of a line comment hides the next line', () => {
    expect(startsWithStandardHeaders('// note \\\n#include <bits/stdc++.h>\n')).toBe(false);
    expect(startsWithStandardHeaders('// note \\  \r\n#include <bits/stdc++.h>\n')).toBe(false);
    expect(startsWithStandardHeaders('/* a \\\n b */\n#include <bits/stdc++.h>\n')).toBe(true);
  });

  it('refuses an unfinished block comment', () => {
    expect(startsWithStandardHeaders('/* #include <bits/stdc++.h>\n')).toBe(false);
  });

  it('stays fast on hostile input', () => {
    const started = performance.now();
    startsWithStandardHeaders(`${'/* x */ '.repeat(200_000)}int`);
    startsWithStandardHeaders(`${'//'.repeat(500_000)}\n`);
    startsWithStandardHeaders(`/*${'*'.repeat(1_000_000)}`);
    startsWithStandardHeaders(' '.repeat(2_000_000));
    expect(performance.now() - started).toBeLessThan(1500);
  });
});

describe('precompiledFor', () => {
  it('uses the precompiled header for a run and a check, in both standards', () => {
    for (const std of ['c++20', 'c++23'] as const) {
      expect(precompiledFor(SOLUTION, clangArgs(256, std), STANDARDS)).toBe(std);
      expect(precompiledFor(SOLUTION, checkArgs(std), STANDARDS)).toBe(std);
    }
  });

  it('has one of its own for code with exceptions', () => {
    const made = new Set(['c++23', 'c++23 with exceptions']);
    expect(precompiledFor(SOLUTION, withExceptions(clangArgs(256, 'c++23')), made)).toBe('c++23 with exceptions');
    expect(precompiledFor(SOLUTION, withExceptions(checkArgs('c++23')), made)).toBe('c++23 with exceptions');
    expect(precompiledFor(SOLUTION, withExceptions(clangArgs(256, 'c++23')), STANDARDS)).toBeNull();
  });

  it('needs the source to start with the include', () => {
    expect(precompiledFor('#include <iostream>\nint main() {}\n', clangArgs(256, 'c++20'), STANDARDS)).toBeNull();
  });

  it('only offers standards that were precompiled', () => {
    expect(precompiledFor(SOLUTION, clangArgs(256, 'c++23'), new Set(['c++20']))).toBeNull();
    expect(precompiledFor(SOLUTION, clangArgs(256, 'c++20'), new Set())).toBeNull();
    expect(precompiledFor(SOLUTION, ['clang++', 'main.cpp'], STANDARDS)).toBeNull();
  });
});

describe('withPch and isPchError', () => {
  it('puts the precompiled header right after the source file', () => {
    expect(withPch(['clang++', 'main.cpp', '-o', 'main.wasm'])).toEqual(['clang++', 'main.cpp', '-include-pch', 'bits/stdc++.h.pch', '-o', 'main.wasm']);
  });

  it('recognises Clang refusing a precompiled header but not ordinary errors', () => {
    expect(isPchError("error: OptimizationLevel differs in precompiled file 'bits/stdc++.h.pch' vs. current file")).toBe(true);
    expect(isPchError("fatal error: malformed or corrupted AST file: 'bits/stdc++.h.pch'")).toBe(true);
    expect(isPchError("main.cpp:3:1: error: unknown type name 'vectr'")).toBe(false);
  });
});
