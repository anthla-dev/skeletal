import BUILDER from '../engine/builder.wasm?url';
import { loadOnce } from '../shared/once-there.js';
import { areKept, arrivesWithin, fetchModule, keepFile, keepUnpackedModule, tool, unpackBytes, unpackModule } from './assets.js';
import { openBuilder } from './builder.js';
import { DATA, MAIN, REST, startClang } from './clang.js';

const HEADER_BYTES = 16_000_000;
const WITHOUT_HEADER_MS = 6000;
const NOT_HERE = 'the compiler isn’t here yet';

const loads = new Map();
const modules = new Map();
let needsRest = false;

function once(name, load) {
  if (!loads.has(name)) {
    loads.set(name, load().catch((error) => {
      loads.delete(name);
      throw error;
    }));
  }
  return loads.get(name);
}

const say = (said, memories = []) => self.postMessage({ text: JSON.stringify(said), memories });

const loadBuilder = async () => openBuilder(await fetchModule(BUILDER));

const loadPart = (name) => once(name, async () => {
  const module = await (name === MAIN ? fetchModule : unpackModule)(tool(name));
  modules.set(name, module);
  self.postMessage({ text: name, module });
});

const keepClang = loadOnce(async () => {
  await Promise.allSettled(loads.values());
  await keepFile(tool(MAIN)).catch(() => {});
  await keepUnpackedModule(tool(REST)).catch(() => {});
});

function takeRest() {
  needsRest = true;
  const rest = modules.get(REST);
  if (!rest) throw new Error(NOT_HERE);
  return rest;
}

function shared(program) {
  const memory = new (globalThis.SharedArrayBuffer ?? ArrayBuffer)(program.length);
  new Uint8Array(memory).set(program);
  return memory;
}

async function build(order, onlyIfKept) {
  const parts = needsRest ? [MAIN, DATA, REST] : [MAIN, DATA];
  if (!onlyIfKept) for (const part of parts) loadPart(part).catch(() => {});
  const builder = await once('builder', loadBuilder);
  const { tools, header } = builder.open(order);
  const missing = [...parts, ...tools, header].filter((name) => name !== null && !loads.has(name));
  if (onlyIfKept && !(await areKept(missing.map(tool)))) throw new Error(NOT_HERE);
  const give = (name, options) => once(name, async () => builder.give(name, await unpackBytes(tool(name), options)));
  const headerArrives = header && give(header, { priority: 'low' }).then(() => true, () => false);
  await Promise.all([...parts.map(loadPart), ...tools.map((name) => give(name))]);
  const isQuick = header !== null && await arrivesWithin(WITHOUT_HEADER_MS, tool(header), HEADER_BYTES, headerArrives);
  say({ compiles: { isQuick } });
  const clang = { main: modules.get(MAIN), data: modules.get(DATA), takeRest };
  const built = builder.build((imports) => startClang(clang, imports));
  if (!needsRest || modules.has(REST)) return built;
  say('loads');
  return build(order, onlyIfKept);
}

async function obey({ order, onlyIfKept }) {
  const start = performance.now();
  const failed = (error) => ({ ok: false, log: '', reason: String(error?.message ?? error), made: null });
  const { made, ...built } = await build(order, onlyIfKept).catch(failed);
  say({ built: { ...built, ms: Math.round(performance.now() - start) } }, made ? [shared(made)] : []);
  if (!onlyIfKept) void keepClang();
}

self.onmessage = ({ data: { text, module } }) => {
  if (module) {
    modules.set(text, module);
    loads.set(text, Promise.resolve());
  } else void obey(JSON.parse(text));
};
