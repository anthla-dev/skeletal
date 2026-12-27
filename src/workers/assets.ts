import { TOOLS_CACHE } from '../core/kept-files';
import { fetchOnceThere } from '../core/once-there';
import { unzstd } from './zstd';

const SIZE = 'x-skeletal-size';
const realFetch = globalThis.fetch.bind(globalThis);

const folder = (name: string, version: string) => new URL(`${import.meta.env.BASE_URL}${name}/${version}/`, self.location.origin).href;

export const CLANG_FILES = folder('clang', __CLANG_VERSION__);
export const CLANGD_FILES = folder('clangd', __CLANGD_VERSION__);

export const NO_DOWNLOAD = 'couldn’t download the compiler. Check your connection, then try again.';

async function openTools(): Promise<Cache | null> {
  try {
    return await caches.open(TOOLS_CACHE);
  } catch {
    return null;
  }
}

function unpacker(start: Uint8Array): TransformStream<Uint8Array, Uint8Array> {
  if (start[0] === 0x28 && start[1] === 0xb5 && start[2] === 0x2f && start[3] === 0xfd) return unzstd(__ZSTD__);
  if (start[0] === 0x1f && start[1] === 0x8b) return new DecompressionStream('gzip') as TransformStream<Uint8Array, Uint8Array>;
  return new TransformStream();
}

const pause = (ms: number) => new Promise((resolve) => setTimeout(resolve, ms));

export const importOnceThere = <T>(url: string): Promise<T> => import(url).catch(async () => {
  const answer = await fetchOnceThere(realFetch, url, pause, { method: 'HEAD' }).catch(() => null);
  if (!answer?.ok) throw new Error(NO_DOWNLOAD);
  return import(`${url}?again`);
});

async function download(url: string, headers: Record<string, string>, init?: RequestInit): Promise<Response> {
  const res = await fetchOnceThere(realFetch, `${url}.bin`, pause, init).catch(() => null);
  if (!res) throw new Error(NO_DOWNLOAD);
  if (!res.ok || !res.body) throw new Error(`could not download ${url}.bin (HTTP ${res.status})`);
  const reader = res.body.getReader();
  const first = await reader.read();
  const raw = new ReadableStream<Uint8Array>({
    start(c) { if (!first.done) c.enqueue(first.value); },
    async pull(c) { const r = await reader.read(); if (r.done) c.close(); else c.enqueue(r.value); },
    cancel: (why) => reader.cancel(why),
  });
  return new Response(raw.pipeThrough(unpacker(first.value ?? new Uint8Array(0))) as ReadableStream, { headers });
}

async function keep(tools: Cache, url: string, file: Response) {
  const contents = await file.arrayBuffer();
  await tools.put(url, new Response(contents, { headers: { ...Object.fromEntries(file.headers), [SIZE]: String(contents.byteLength) } }));
}

export async function unpack<T>(url: string, read: (file: Response) => Promise<T>, headers: Record<string, string> = {}, init?: RequestInit): Promise<T> {
  const tools = await openTools();
  const kept = await tools?.match(url);
  if (kept) {
    try {
      return await read(kept);
    } catch {
      await tools?.delete(url);
    }
  }
  const file = await download(url, headers, init);
  if (tools) void keep(tools, url, file.clone()).catch(() => undefined);
  return read(file);
}

async function readBytes(file: Response): Promise<Uint8Array<ArrayBuffer>> {
  const bytes = new Uint8Array(await file.arrayBuffer());
  const size = file.headers.get(SIZE);
  if (size !== null && Number(size) !== bytes.length) throw new Error('a kept file is cut short');
  return bytes;
}

export const unpackBytes = (url: string, init?: RequestInit) => unpack(url, readBytes, {}, init);

export type Folder = { [name: string]: Folder | string };

export const pbdsHeaders = () => unpack(`${CLANG_FILES}${__HEADERS__['pb_ds.json']}`, (file): Promise<Folder> => file.json());
