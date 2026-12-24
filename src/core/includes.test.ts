import { describe, expect, it } from 'vitest';
import { codeOf, includedFiles, includesPbds, needsTestlib, sameCode, sameFiles } from './includes';
import { freshProblem } from './problem';

describe('the files a program includes', () => {
  it('are found through other files too, and nothing else is', () => {
    const files = { 'a.h': '#include "b.h"\n#include <vector>\n', 'b.h': '  #  include "./a.h"\n', 'c.h': '', in1: '#include "c.h"' };
    expect(includedFiles('#include "a.h"\n#include "missing.h"\n// #include "c.h"\n', files)).toEqual({ 'a.h': files['a.h'], 'b.h': files['b.h'] });
    expect(includedFiles('int main() {}', files)).toEqual({});
  });

  it('never include a name that only objects have', () => {
    expect(includedFiles('#include "constructor"\n#include "toString"\n', {})).toEqual({});
  });

  it('can call for pb_ds, in any of them', () => {
    expect(includesPbds('#include <bits/stdc++.h>\n#include <ext/pb_ds/assoc_container.hpp>\n', {})).toBe(true);
    expect(includesPbds('  # include <bits/extc++.h>\n', {})).toBe(true);
    expect(includesPbds('#include "tree.h"\n', { 'tree.h': '#include <ext/pb_ds/tree_policy.hpp>\n' })).toBe(true);
    expect(includesPbds('// #include <ext/pb_ds/tree_policy.hpp>\n#include <ext/rope>\n', {})).toBe(false);
  });

  it('can call for testlib.h, in any of them, unless the problem has its own', () => {
    expect(needsTestlib('#include "testlib.h"\n', {})).toBe(true);
    expect(needsTestlib('  # include <testlib.h>\n', {})).toBe(true);
    expect(needsTestlib('#include "a.h"\n', { 'a.h': '#include "./testlib.h"\n' })).toBe(true);
    expect(needsTestlib('#include "testlib.h"\n', { 'testlib.h': '' })).toBe(false);
    expect(needsTestlib('// #include "testlib.h"\n#include "mytestlib.h"\n', {})).toBe(false);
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
