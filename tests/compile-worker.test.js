import { afterAll, expect, it } from 'vitest';
import { TOOLS_CACHE } from '../src/engine/constants.js';
import { startWorker } from '../src/page/workers.js';

const FILES_WITH = { 'int x;': 9, 'void f() { throw 1; }': 14, '#include <bits/extc++.h>': 15 };
const NEEDS_THE_REST = 'int main(int count, char**) { static void* places[] = {&&first, &&second}; goto *places[count & 1]; first: second: return 0; }\n';

const worker = startWorker('compile');

const build = (source, onlyIfKept) => new Promise((resolve) => {
  const steps = [];
  worker.onmessage = ({ data: { text, module, memories } }) => {
    if (module) return;
    const said = JSON.parse(text);
    if (said.built) resolve({ ...said.built, steps, linked: memories[0]?.byteLength ?? 0 });
    else steps.push(said.compiles ? 'compiles' : said);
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

it('a program that needs the rest of the compiler is built again as soon as that is there, and the next one at once', async () => {
  for (const steps of [['compiles', 'loads', 'compiles'], ['compiles']]) {
    const built = await build(NEEDS_THE_REST, true);
    expect([built.ok, built.linked > 0, built.steps]).toEqual([true, true, steps]);
  }
});
