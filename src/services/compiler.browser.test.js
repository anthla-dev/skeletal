import { describe, expect, it } from 'vitest';
import { build, check } from './runs.test-support.js';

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

const LONGEST_PAUSE_MS = 1000;

describe('the compile queue, with the real compiler in this browser', () => {
  it('checks code without building it and finds the same problems a build does', async () => {
    const checked = await check(BROKEN);
    expect(checked.map((d) => [d.line, d.severity])).toEqual([[3, 'warning'], [5, 'error']]);
    expect((await build(BROKEN)).diagnostics).toEqual(checked);
  });

  it('keeps the warnings of code it has already built', async () => {
    const warns = '#include <bits/stdc++.h>\nint main() { int unused; std::cout << 2; }\n';
    const first = await build(warns);
    const again = await build(warns);
    expect([first.cached, again.cached]).toEqual([false, true]);
    expect(again.diagnostics.map((d) => [d.line, d.severity])).toEqual([[2, 'warning']]);
    expect(again.output).toBe(first.output);
  });

  it('stops a slow check for a build, and comes back to it', async () => {
    await build(OK);
    let isChecked = false;
    const slow = check(SLOW).finally(() => { isChecked = true; });
    await new Promise((resolve) => setTimeout(resolve, LONGEST_PAUSE_MS));
    expect(await build(`${OK}\n`)).toMatchObject({ ok: true, cached: false });
    expect(isChecked).toBe(false);
    expect(await slow).toEqual([]);
  });

  describe('with files that the code includes', () => {
    const USES = '#include <bits/stdc++.h>\n#include "lib.h"\nint main() { std::cout << twice(4); }\n';
    const LIB = { 'lib.h': '#include "./deep.h"\n', 'deep.h': '#pragma once\n#include "lib.h"\ninline int twice(int x) { return 2 * x; }\n' };

    it('builds, and builds again only when one of those files changes', async () => {
      const first = await build(USES, { files: { ...LIB, in1: '1' } });
      expect([first.ok, first.output, first.cached]).toEqual([true, '', false]);
      expect((await build(USES, { files: { ...LIB, in1: '2' } })).cached).toBe(true);
      const changed = await build(USES, { files: { ...LIB, 'deep.h': `${LIB['deep.h']}\n` } });
      expect([changed.ok, changed.cached]).toEqual([true, false]);
    });

    it('names the file that an error or a warning is in, for a build and for a check', async () => {
      const files = { 'lib.h': '#pragma once\ninline int one() { int unused; return 1; }\ninline int twice(int x) { return x * y; }\n' };
      const built = await build(USES, { files });
      expect(built.ok).toBe(false);
      expect(built.diagnostics.map((d) => [d.file, d.line, d.severity])).toEqual([['lib.h', 2, 'warning'], ['lib.h', 3, 'error']]);
      expect(await check(USES, { files })).toEqual(built.diagnostics);
    });

    it('says which file is missing, on the line that includes it', async () => {
      const built = await build(USES, { files: { 'other.h': '' } });
      expect(built.diagnostics.map((d) => [d.file, d.line, d.message])).toEqual([[undefined, 2, "'lib.h' file not found"]]);
    });

    it('can’t be broken by files named like its own', async () => {
      const source = '#include <bits/stdc++.h>\n#include "main.wasm"\n#include "fast-io.o"\nint main() { std::cout << twice(one); }\n';
      const files = { 'main.wasm': 'inline int twice(int x) { return 2 * x; }\n', 'fast-io.o': 'const int one = 1;\n', bits: '', 'main.cpp': 'broken' };
      expect(await build(source, { files })).toMatchObject({ ok: true, output: '' });
      const broken = await build(source.replace('one)', 'two)'), { files });
      expect(broken).toMatchObject({ ok: false, reason: null });
      expect(broken.diagnostics.map((d) => d.message)).toEqual([expect.stringContaining("'two'")]);
      expect((await build(USES, { files: LIB })).ok).toBe(true);
    });
  });
});
