import { CLANGD_VERSION, CLANG_VERSION, TOOLS, TOOLS_CACHE } from '../engine/constants.js';
import ZSTD from '../engine/zstd.wasm?url';
import { fetchOnceThere, loadOnce } from '../shared/once-there.js';
import { unzstd } from './zstd.js';

const SIZE = 'x-skeletal-size';
const WASM = { 'content-type': 'application/wasm' };
const LATER = { priority: 'low' };
const LOOK_AGAIN_MS = 1000;
const NO_DOWNLOAD = 'couldn’t download the compiler. Check your connection, then try again.';

const folder = (name, version) => new URL(`${import.meta.env.BASE_URL}${name}/${version}/`, self.location.origin).href;

const CLANG_FILES = folder('clang', CLANG_VERSION);
export const CLANGD_FILES = folder('clangd', CLANGD_VERSION);

export const tool = (name) => `${CLANG_FILES}${TOOLS[name]}`;

const pause = (ms) => new Promise((resolve) => { setTimeout(resolve, ms); });

export async function fetchFile(url, options) {
  const answer = await fetchOnceThere(fetch, url, pause, options).catch(() => null);
  if (!answer) throw new Error(NO_DOWNLOAD);
  if (!answer.ok) throw new Error(`could not download ${url} (HTTP ${answer.status})`);
  return answer;
}

export const importFile = (url) => import(url).catch(async () => {
  await fetchFile(url, { method: 'HEAD' });
  return import(`${url}?again`);
});

async function openTools() {
  try {
    return await caches.open(TOOLS_CACHE);
  } catch {
    return null;
  }
}

const compileStreaming = (file) => WebAssembly.compileStreaming(file);

const loadDecoder = loadOnce(() => compileStreaming(fetchFile(ZSTD)));

const received = new Map();

async function download(url, headers, options) {
  const [{ body }, zstd] = await Promise.all([fetchFile(`${url}.bin`, options), loadDecoder()]);
  received.set(url, 0);
  const counted = new TransformStream({
    transform(chunk, controller) {
      received.set(url, received.get(url) + chunk.length);
      controller.enqueue(chunk);
    },
  });
  return new Response(body.pipeThrough(counted).pipeThrough(unzstd(zstd)), { headers });
}

export async function arrivesWithin(mostMs, url, bytes, arrives) {
  const start = performance.now();
  const had = received.get(url) ?? 0;
  for (;;) {
    const isThere = await Promise.race([arrives, pause(LOOK_AGAIN_MS)]);
    if (isThere !== undefined) return isThere;
    const waited = performance.now() - start;
    const expected = waited * (bytes - had) / (received.get(url) - had);
    if (waited >= mostMs || expected > mostMs) return false;
  }
}

async function keep(tools, url, file) {
  const contents = await file.arrayBuffer();
  await tools.put(url, new Response(contents, { headers: { ...Object.fromEntries(file.headers), [SIZE]: contents.byteLength } }));
}

async function* copiesOf(url, tools, headers, options) {
  const kept = await tools?.match(url);
  if (kept) yield kept;
  for (const from of [{}, { cache: 'reload' }]) {
    const file = await download(url, headers, { ...options, ...from });
    if (tools) keep(tools, url, file.clone()).catch(() => {});
    yield file;
  }
}

async function unpack(url, read, headers = {}, options = {}) {
  const tools = await openTools();
  let damage;
  for await (const file of copiesOf(url, tools, headers, options)) {
    try {
      return await read(file);
    } catch (error) {
      damage = error;
      await tools?.delete(url);
    }
  }
  throw damage;
}

async function readBytes(file) {
  const bytes = new Uint8Array(await file.arrayBuffer());
  const size = file.headers.get(SIZE);
  if (size !== null && Number(size) !== bytes.length) throw new Error('a kept file is cut short');
  return bytes;
}

export const unpackBytes = (url, options) => unpack(url, readBytes, {}, options);

export const unpackModule = (url) => unpack(url, compileStreaming, WASM);

export async function fetchModule(url) {
  const file = await fetchFile(url);
  try {
    return await compileStreaming(file);
  } catch {
    await (await openTools())?.delete(url);
    return compileStreaming(fetchFile(url, { cache: 'reload' }));
  }
}

export async function areKept(urls) {
  const tools = await openTools();
  const kept = new Set((await tools?.keys())?.map(({ url }) => url));
  return urls.every((url) => kept.has(url));
}

const sizeOf = async (file) => (await file.blob()).size;

async function isWhole(tools, url) {
  const [kept, [request]] = await Promise.all([tools.match(url), tools.keys(url)]);
  return kept !== undefined && Number(kept.headers.get(SIZE) ?? request?.headers.get(SIZE)) === await sizeOf(kept);
}

async function keepUnlessWhole(url, keepIn) {
  const tools = await openTools();
  if (!tools || await isWhole(tools, url)) return;
  await tools.delete(url);
  await keepIn(tools);
}

export const keepFile = (url) => keepUnlessWhole(url, async (tools) => {
  const file = await fetchFile(url, LATER);
  const size = await sizeOf(file.clone());
  await tools.put(new Request(url, { headers: { [SIZE]: size } }), file);
});

export const keepUnpackedModule = (url) => keepUnlessWhole(url, async (tools) => keep(tools, url, await download(url, WASM, LATER)));
