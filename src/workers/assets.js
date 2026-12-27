import { CLANGD_VERSION, CLANG_VERSION, TOOLS, TOOLS_CACHE } from '../engine/constants.js';
import ZSTD from '../engine/zstd.wasm?url';
import { fetchOnceThere, loadOnce } from '../shared/once-there.js';
import { unzstd } from './zstd.js';

const SIZE = 'x-skeletal-size';
const NO_DOWNLOAD = 'couldn’t download the compiler. Check your connection, then try again.';

const folder = (name, version) => new URL(`${import.meta.env.BASE_URL}${name}/${version}/`, self.location.origin).href;

const CLANG_FILES = folder('clang', CLANG_VERSION);
export const CLANGD_FILES = folder('clangd', CLANGD_VERSION);

export const tool = (name) => `${CLANG_FILES}${TOOLS[name]}`;

export const pause = (ms) => new Promise((resolve) => { setTimeout(resolve, ms); });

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

const loadDecoder = loadOnce(() => WebAssembly.compileStreaming(fetchFile(ZSTD)));

async function download(url, headers, options) {
  const [{ body }, zstd] = await Promise.all([fetchFile(`${url}.bin`, options), loadDecoder()]);
  return new Response(body.pipeThrough(unzstd(zstd)), { headers });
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

export async function unpack(url, read, headers = {}, options = {}) {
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

export async function areKept(urls) {
  const tools = await openTools();
  const kept = new Set((await tools?.keys())?.map(({ url }) => url));
  return urls.every((url) => kept.has(url));
}
