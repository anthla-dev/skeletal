import { describe, expect, it } from 'vitest';
import type { Files } from '../core/files';
import type { Standard } from '../core/problem';
import { readLog } from '../engine/code';
import { check, compile } from './compiler';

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

const STD: Standard = 'c++23';

const build = (source: string, files: Files = {}) => compile({ source, std: STD, files, memoryLimitMb: 256 }).result;

const startCheck = (source: string, files: Files = {}) => check({ source, std: STD, files });

const messagesOf = (log: string | undefined, files: Files = {}) => readLog(log ?? '', Object.keys(files)).messages;

describe('the compile queue, with the real compiler in this browser', () => {
  it('checks code without building it and finds the same problems a build does', async () => {
    const checked = await startCheck(BROKEN).result;
    const built = await build(BROKEN);
    expect(checked?.program).toBeNull();
    expect(messagesOf(checked?.log)).toEqual(messagesOf(built.log));
    expect(messagesOf(checked?.log).map((d) => [d.line, d.severity])).toEqual([[3, 'warning'], [5, 'error']]);
  });

  it('keeps the warnings of code it has already built', async () => {
    const warns = '#include <bits/stdc++.h>\nint main() { int unused; std::cout << 2; }\n';
    const first = await build(warns);
    const again = await build(warns);
    expect([first.cached, again.cached]).toEqual([false, true]);
    expect(messagesOf(again.log).map((d) => [d.line, d.severity])).toEqual([[2, 'warning']]);
    expect(again.log).toBe(first.log);
  });

  it('stops a slow check for a build, and skips the checks queued behind it', async () => {
    await build(OK);
    const slow = startCheck(SLOW);
    const queued = startCheck(`${OK}\n`);
    await new Promise((resolve) => setTimeout(resolve, 200));
    const built = await build(`${OK}\n\n`);
    expect(built.ok).toBe(true);
    expect(await slow.result).toBeNull();
    expect(await queued.result).toBeNull();
    expect((await startCheck(SLOW).result)?.log).toBe('');
  });

  it('lets a quick check finish before a build instead of restarting the compiler', async () => {
    await build(OK);
    const quick = startCheck(BROKEN);
    await new Promise((resolve) => setTimeout(resolve, 20));
    const built = await build(`${OK}\n\n\n`);
    expect(built.ok).toBe(true);
    expect(messagesOf((await quick.result)?.log)).toHaveLength(2);
  });

  describe('with files that the code includes', () => {
    const USES = '#include <bits/stdc++.h>\n#include "lib.h"\nint main() { std::cout << twice(4); }\n';
    const LIB = { 'lib.h': '#include "./deep.h"\n', 'deep.h': '#pragma once\n#include "lib.h"\ninline int twice(int x) { return 2 * x; }\n' };

    it('builds, and builds again only when one of those files changes', async () => {
      const first = await build(USES, { ...LIB, in1: '1' });
      expect([first.ok, first.log, first.cached]).toEqual([true, '', false]);
      expect((await build(USES, { ...LIB, in1: '2' })).cached).toBe(true);
      const changed = await build(USES, { ...LIB, 'deep.h': `${LIB['deep.h']}\n` });
      expect([changed.ok, changed.cached]).toEqual([true, false]);
    });

    it('names the file that an error or a warning is in, for a build and for a check', async () => {
      const files = { 'lib.h': '#pragma once\ninline int one() { int unused; return 1; }\ninline int twice(int x) { return x * y; }\n' };
      const built = await build(USES, files);
      expect(built.ok).toBe(false);
      const found = messagesOf(built.log, files).map((d) => [d.file, d.line, d.severity]);
      expect(found).toEqual([['lib.h', 2, 'warning'], ['lib.h', 3, 'error']]);
      const checked = await startCheck(USES, files).result;
      expect(messagesOf(checked?.log, files).map((d) => [d.file, d.line, d.severity])).toEqual(found);
    });

    it('says which file is missing, on the line that includes it', async () => {
      const built = await build(USES, { 'other.h': '' });
      expect(messagesOf(built.log).map((d) => [d.file, d.line, d.message])).toEqual([[undefined, 2, "'lib.h' file not found"]]);
    });

    it('can’t be broken by files named like its own', async () => {
      const source = '#include <bits/stdc++.h>\n#include "main.wasm"\n#include "fast-io.o"\nint main() { std::cout << twice(one); }\n';
      const files = { 'main.wasm': 'inline int twice(int x) { return 2 * x; }\n', 'fast-io.o': 'const int one = 1;\n', bits: '', 'main.cpp': 'broken' };
      expect(await build(source, files)).toMatchObject({ ok: true, log: '' });
      const broken = await build(source.replace('one)', 'two)'), files);
      expect(broken).toMatchObject({ ok: false, reason: null, program: null });
      expect(messagesOf(broken.log).map((d) => d.message)).toEqual([expect.stringContaining("'two'")]);
      expect((await build(USES, LIB)).ok).toBe(true);
    });
  });
});
