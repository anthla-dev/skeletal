import { describe, expect, it } from 'vitest';
import type { Files } from './files';
import { codeOf, readCode, sameCode, sameFiles } from './includes';
import { freshProblem } from './problem';

describe('the files a program includes', () => {
  const included = (source: string, files: Files) => readCode(source, files).files;

  it('are found through other files too, and nothing else is', () => {
    const files = { 'a.h': '#include "b.h"\n#include <vector>\n', 'b.h': '  #  include "./a.h"\n', 'c.h': '', in1: '#include "c.h"' };
    expect(included('#include "a.h"\n#include "missing.h"\n// #include "c.h"\n', files)).toEqual({ 'a.h': files['a.h'], 'b.h': files['b.h'] });
    expect(included('int main() {}', files)).toEqual({});
  });

  it('never include a name that only objects have', () => {
    expect(included('#include "constructor"\n#include "toString"\n', {})).toEqual({});
  });

  it('count as part of the code, wherever something is used', () => {
    const files = { 'a.h': '#include "tree.h"\nvoid f() { throw 1; }\n', 'tree.h': '#include <ext/pb_ds/tree_policy.hpp>\n', 'other.h': '#include "testlib.h"\n' };
    expect(readCode('#include <bits/stdc++.h>\n#include "a.h"\n', files)).toMatchObject({
      usesExceptions: true, usesPbDs: true, usesTestlib: false, startsWithStandardHeaders: true,
    });
    expect(readCode('#include "other.h"\n#include <bits/stdc++.h>\n', files)).toMatchObject({
      usesExceptions: false, usesPbDs: false, usesTestlib: true, startsWithStandardHeaders: false,
    });
  });

  it('are the same only with the same names and text, in any order', () => {
    expect(sameFiles({ a: '1', b: '2' }, { b: '2', a: '1' })).toBe(true);
    expect(sameFiles({ a: '1' }, { a: '2' })).toBe(false);
    expect(sameFiles({ a: '1' }, { b: '1' })).toBe(false);
    expect(sameFiles({}, { a: '1' })).toBe(false);
    expect(sameFiles({ constructor: '1' }, { a: '1' })).toBe(false);
  });

  it('make code different when they change, unlike files that it doesn’t include', () => {
    const p = { ...freshProblem('#include "a.h"\n'), files: { 'a.h': 'int a;', in1: '1' } };
    expect(sameCode(codeOf(p), codeOf({ ...p, files: { ...p.files, in1: '2' } }))).toBe(true);
    expect(sameCode(codeOf(p), codeOf({ ...p, files: { ...p.files, 'a.h': 'int b;' } }))).toBe(false);
    expect(sameCode(codeOf(p), codeOf({ ...p, std: 'c++20' }))).toBe(false);
    expect(sameCode(codeOf(p), null)).toBe(false);
  });
});
