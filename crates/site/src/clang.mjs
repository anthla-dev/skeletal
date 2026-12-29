import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { openBuilder } from '../../../src/workers/builder.js';

const [folder, clangFile] = process.argv.slice(2);

const read = (name) => readFileSync(join(folder, name));
const load = (path) => new WebAssembly.Module(readFileSync(path));

const { orders, given } = JSON.parse(read('task.json'));
const builder = openBuilder(load('src/engine/builder.wasm'));
const clang = load(clangFile);

for (const [number, name] of given.entries()) builder.give(name, read(`given-${number}`));
for (const [number, order] of orders.entries()) {
  builder.open(order);
  const { log, reason, made } = builder.build(clang);
  if (log || reason) throw new Error(`${log}${reason ?? ''}`);
  writeFileSync(join(folder, `made-${number}`), made);
}
