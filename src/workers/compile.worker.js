import BUILDER from '../engine/builder.wasm?url';
import { areKept, fetchFile, pause, tool, unpack, unpackBytes } from './assets.js';
import { openBuilder } from './builder.js';

const CLANG = 'llvm.core.wasm';
const HEADER_WAIT_MS = 3000;

const loads = new Map();
const arrived = new Set();
const waitedFor = new Set();

const compileStreaming = (file) => WebAssembly.compileStreaming(file);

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

const loadBuilder = async () => openBuilder(await compileStreaming(fetchFile(BUILDER)));

async function loadClang() {
  const clang = await unpack(tool(CLANG), compileStreaming, { 'content-type': 'application/wasm' });
  self.postMessage({ module: clang });
  return clang;
}

async function isThereInTime(header, arrives) {
  if (!arrived.has(header) && !waitedFor.has(header)) {
    waitedFor.add(header);
    await Promise.race([arrives, pause(HEADER_WAIT_MS)]);
  }
  return arrived.has(header);
}

function shared(program) {
  const memory = new (globalThis.SharedArrayBuffer ?? ArrayBuffer)(program.length);
  new Uint8Array(memory).set(program);
  return memory;
}

async function build(order, onlyIfKept) {
  if (!onlyIfKept) once(CLANG, loadClang).catch(() => {});
  const builder = await once('builder', loadBuilder);
  const { tools, header } = builder.open(order);
  const missing = [CLANG, ...tools, header].filter((name) => name !== null && !loads.has(name));
  if (onlyIfKept && !(await areKept(missing.map(tool)))) throw new Error('the compiler isn’t here yet');
  const give = (name, options) => once(name, async () => {
    builder.give(name, await unpackBytes(tool(name), options));
    arrived.add(name);
  });
  const headerArrives = header && give(header, { priority: 'low' }).catch(() => {});
  const [clang] = await Promise.all([once(CLANG, loadClang), ...tools.map((name) => give(name))]);
  const isQuick = header !== null && await isThereInTime(header, headerArrives);
  say({ isQuick });
  return builder.build(clang);
}

async function obey({ order, onlyIfKept }) {
  const start = performance.now();
  const failed = (error) => ({ ok: false, log: '', reason: String(error?.message ?? error), made: null });
  const { made, ...built } = await build(order, onlyIfKept).catch(failed);
  say({ built: { ...built, ms: Math.round(performance.now() - start) } }, made ? [shared(made)] : []);
}

self.onmessage = ({ data: { text, module } }) => {
  if (module) loads.set(CLANG, Promise.resolve(module));
  else void obey(JSON.parse(text));
};
