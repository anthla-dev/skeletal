const realFetch = globalThis.fetch.bind(globalThis);

const folder = (name: string, version: string) => new URL(`${import.meta.env.BASE_URL}${name}/${version}/`, self.location.origin).href;

export const CLANG_FILES = folder('clang', __CLANG_VERSION__);
export const CLANGD_FILES = folder('clangd', __CLANGD_VERSION__);

export async function unpack(url: string, init?: RequestInit, headers: Record<string, string> = {}): Promise<Response> {
  const res = await realFetch(`${url}.bin`, init);
  if (!res.ok || !res.body) throw new Error(`could not download ${url}.bin (HTTP ${res.status})`);
  const reader = res.body.getReader();
  const first = await reader.read();
  const gz = !first.done && first.value[0] === 0x1f && first.value[1] === 0x8b;
  const raw = new ReadableStream<Uint8Array>({
    start(c) { if (!first.done) c.enqueue(first.value); },
    async pull(c) { const r = await reader.read(); if (r.done) c.close(); else c.enqueue(r.value); },
    cancel: (why) => reader.cancel(why),
  });
  return new Response(gz ? (raw.pipeThrough(new DecompressionStream('gzip') as never) as ReadableStream) : raw, { headers });
}

export type Folder = { [name: string]: Folder | string };

export const unpackBytes = async (url: string, init?: RequestInit) => new Uint8Array(await (await unpack(url, init)).arrayBuffer());

export async function pbdsHeaders(): Promise<Folder> {
  return JSON.parse(new TextDecoder().decode(await unpackBytes(`${CLANG_FILES}${__HEADERS__.pb_ds}`))) as Folder;
}
