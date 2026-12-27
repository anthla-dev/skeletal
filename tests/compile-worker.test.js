import { afterAll, expect, it } from 'vitest';
import { TOOLS_CACHE } from '../src/engine/constants.js';
import { startWorker } from '../src/page/workers.js';

const FILES_WITH = { 'int x;': 7, 'void f() { throw 1; }': 12, '#include <bits/extc++.h>': 13 };

const worker = startWorker('compile');

const build = (source, onlyIfKept) => new Promise((resolve) => {
  worker.onmessage = ({ data: { text, memories } }) => {
    const { built } = JSON.parse(text ?? '{}');
    if (built) resolve({ ...built, linked: memories[0]?.byteLength ?? 0 });
  };
  const program = { name: 'main.cpp', std: 'c++23', source, files: {} };
  worker.postMessage({ text: JSON.stringify({ order: { build: { program, memoryLimitMb: 256 } }, onlyIfKept }) });
});

const kept = async () => (await (await caches.open(TOOLS_CACHE)).keys()).length;

afterAll(() => worker.terminate());

it('a program is built early only once the browser has the files that it needs', async () => {
  await caches.delete(TOOLS_CACHE);
  for (const [line, files] of Object.entries(FILES_WITH)) {
    const source = `#include <bits/stdc++.h>\n${line}\nint main() {}\n`;
    const before = await kept();
    expect(await build(source, true)).toMatchObject({ ok: false, reason: 'the compiler isn’t here yet', linked: 0 });
    expect(await kept()).toBe(before);
    expect((await build(source, false)).ok).toBe(true);
    await expect.poll(kept, { timeout: 10_000 }).toBe(files);
    const early = await build(`${source}\n`, true);
    expect([early.ok, early.linked > 0]).toEqual([true, true]);
  }
});
