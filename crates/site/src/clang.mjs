import { readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { openBuilder } from '../../../src/workers/builder.js';

const [folder, clangFile] = process.argv.slice(2);

const load = (path) => new WebAssembly.Module(readFileSync(path));

const { orders, given } = JSON.parse(readFileSync(join(folder, 'task.json')));
const builder = openBuilder(load('src/engine/builder.wasm'));
const clang = load(clangFile);
const markNames = WebAssembly.Module.exports(clang).map(({ name }) => name).filter((name) => name.startsWith('marks '));
const marks = markNames.map(() => 0);

function build(order, number) {
  const started = [];
  builder.open(order);
  const { made, ...built } = builder.build((imports) => {
    started.push(new WebAssembly.Instance(clang, imports).exports);
    return started.at(-1);
  });
  for (const program of started) for (const [i, name] of markNames.entries()) marks[i] |= program[name].value;
  if (made) writeFileSync(join(folder, `made-${number}`), made);
  return built;
}

for (const [name, path] of given) builder.give(name, readFileSync(path));
const built = orders.map(build);
writeFileSync(join(folder, 'done.json'), JSON.stringify({ built, marks }));
