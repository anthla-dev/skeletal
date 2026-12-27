import { expect, it } from 'vitest';
import { TOOLS_CACHE } from '../engine/contract';
import { compile } from './compiler';

const FILES_WITH = { 'int x;': 7, 'void f() { throw 1; }': 12, '#include <bits/extc++.h>': 13 };

const build = (source, options) => compile({ source, std: 'c++23', files: {}, memoryLimitMb: 256 }, options).result;
const early = (source) => build(source, { onlyIfKept: true });
const kept = async () => (await (await caches.open(TOOLS_CACHE)).keys()).length;

it('a program is built early only once the browser has the files that it needs', async () => {
  await caches.delete(TOOLS_CACHE);
  for (const [line, files] of Object.entries(FILES_WITH)) {
    const source = `#include <bits/stdc++.h>\n${line}\nint main() {}\n`;
    const before = await kept();
    expect(await early(source)).toMatchObject({ ok: false, reason: 'the compiler isn’t here yet' });
    expect(await kept()).toBe(before);
    expect((await build(source)).ok).toBe(true);
    await expect.poll(kept, { timeout: 10_000 }).toBe(files);
    expect(await early(`${source}\n`)).toMatchObject({ ok: true, cached: false });
  }
});
