import { describe, expect, it } from 'vitest';
import { isPchError, pchStandard, startsWithBitsInclude, withPch } from './pch';
import { checkArgs, clangArgs } from './toolchain';

const STANDARDS = new Set(['c++20', 'c++23']);
const SOLUTION = '#include <bits/stdc++.h>\nusing namespace std;\nint main() {}\n';

describe('startsWithBitsInclude', () => {
  it('accepts the include after blank lines, comments and a byte order mark', () => {
    expect(startsWithBitsInclude(SOLUTION)).toBe(true);
    expect(startsWithBitsInclude('\uFEFF\n\n  // A. Watermelon\n/* author */\n#  include<bits/stdc++.h>\n')).toBe(true);
    expect(startsWithBitsInclude('#include <bits/stdc++.h> // everything\n')).toBe(true);
  });

  it('refuses anything that could change what the header means', () => {
    expect(startsWithBitsInclude('#define _GLIBCXX_DEBUG\n#include <bits/stdc++.h>\n')).toBe(false);
    expect(startsWithBitsInclude('#pragma GCC optimize("O3")\n#include <bits/stdc++.h>\n')).toBe(false);
    expect(startsWithBitsInclude('#include <iostream>\n#include <bits/stdc++.h>\n')).toBe(false);
    expect(startsWithBitsInclude('#include "bits/stdc++.h"\n')).toBe(false);
    expect(startsWithBitsInclude('int x;\n')).toBe(false);
    expect(startsWithBitsInclude('')).toBe(false);
  });

  it('knows that a backslash at the end of a line comment hides the next line', () => {
    expect(startsWithBitsInclude('// note \\\n#include <bits/stdc++.h>\n')).toBe(false);
    expect(startsWithBitsInclude('// note \\  \r\n#include <bits/stdc++.h>\n')).toBe(false);
    expect(startsWithBitsInclude('/* a \\\n b */\n#include <bits/stdc++.h>\n')).toBe(true);
  });

  it('refuses an unfinished block comment', () => {
    expect(startsWithBitsInclude('/* #include <bits/stdc++.h>\n')).toBe(false);
  });

  it('stays fast on hostile input', () => {
    const started = performance.now();
    startsWithBitsInclude(`${'/* x */ '.repeat(200_000)}int`);
    startsWithBitsInclude(`${'//'.repeat(500_000)}\n`);
    startsWithBitsInclude(`/*${'*'.repeat(1_000_000)}`);
    startsWithBitsInclude(' '.repeat(2_000_000));
    expect(performance.now() - started).toBeLessThan(1500);
  });
});

describe('pchStandard', () => {
  it('uses the precompiled header for a run and a check, in both standards', () => {
    for (const std of ['c++20', 'c++23'] as const) {
      expect(pchStandard(SOLUTION, clangArgs(256, std), STANDARDS)).toBe(std);
      expect(pchStandard(SOLUTION, checkArgs(std), STANDARDS)).toBe(std);
    }
  });

  it('needs the source to start with the include', () => {
    expect(pchStandard('#include <iostream>\nint main() {}\n', clangArgs(256, 'c++20'), STANDARDS)).toBeNull();
  });

  it('only offers standards that were precompiled', () => {
    expect(pchStandard(SOLUTION, clangArgs(256, 'c++23'), new Set(['c++20']))).toBeNull();
    expect(pchStandard(SOLUTION, clangArgs(256, 'c++20'), new Set())).toBeNull();
    expect(pchStandard(SOLUTION, ['clang++', 'main.cpp'], STANDARDS)).toBeNull();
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
