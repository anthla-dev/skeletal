import { readFileSync } from 'node:fs';
import { gzipSync, zstdCompressSync } from 'node:zlib';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const served = new Map();
const downloads = [];
const modes = [];
const kept = new Map();
let room = true;

const files = {
  keys: async () => [...kept.keys()].map((url) => ({ url })),
  match: async (url) => kept.get(url)?.clone(),
  delete: async (url) => kept.delete(url),
  put: async (url, file) => {
    const bytes = await file.arrayBuffer();
    if (!room) throw new DOMException('full', 'QuotaExceededError');
    kept.set(url, new Response(bytes, { headers: file.headers }));
  },
};

vi.stubGlobal('self', { location: { origin: 'https://site.test' } });
const decoder = readFileSync('src/engine/zstd.wasm');

vi.stubGlobal('fetch', async (url, options) => {
  if (url.endsWith('/zstd.wasm')) return new Response(decoder, { headers: { 'content-type': 'application/wasm' } });
  downloads.push(url);
  modes.push(options?.cache);
  return (served.get(url) ?? (() => Promise.resolve(new Response('', { status: 404 }))))();
});
const { areKept, tool, unpack, unpackBytes } = await import('./assets.js');

const URL_OF = 'https://site.test/tool.wasm';
const text = async (bytes) => new TextDecoder().decode(await bytes);
const serve = (contents, length) => served.set(`${URL_OF}.bin`, () => Promise.resolve(new Response(zstdCompressSync(contents).subarray(0, length))));

beforeEach(() => {
  served.clear();
  kept.clear();
  downloads.length = 0;
  modes.length = 0;
  vi.useRealTimers();
  room = true;
  vi.stubGlobal('caches', { open: async () => files });
});

describe('the compiler files', () => {
  it('are unpacked, kept, and not downloaded again', async () => {
    serve('contents');
    expect(await text(unpackBytes(URL_OF))).toBe('contents');
    await vi.waitFor(() => expect(kept.has(URL_OF)).toBe(true));
    expect(await text(unpackBytes(URL_OF))).toBe('contents');
    expect(downloads).toEqual([`${URL_OF}.bin`]);
  });

  it('are kept with the type that the browser needs to compile them', async () => {
    serve('contents');
    const type = (file) => Promise.resolve(file.headers.get('content-type'));
    expect(await unpack(URL_OF, type, { 'content-type': 'application/wasm' })).toBe('application/wasm');
    await vi.waitFor(() => expect(kept.has(URL_OF)).toBe(true));
    expect(await unpack(URL_OF, type)).toBe('application/wasm');
  });

  it('are downloaded again if the kept copy is damaged', async () => {
    serve('good');
    kept.set(URL_OF, new Response('bad'));
    const read = vi.fn(async (file) => {
      const contents = await file.text();
      if (contents === 'bad') throw new Error('damaged');
      return contents;
    });
    expect(await unpack(URL_OF, read)).toBe('good');
    expect(read).toHaveBeenCalledTimes(2);
    await vi.waitFor(async () => expect(await kept.get(URL_OF)?.clone().text()).toBe('good'));
  });

  it('are kept only once they have arrived whole', async () => {
    const packed = zstdCompressSync('all of it');
    let finish;
    served.set(`${URL_OF}.bin`, () => Promise.resolve(new Response(new ReadableStream({
      start(controller) {
        controller.enqueue(packed.subarray(0, 8));
        finish = () => {
          controller.enqueue(packed.subarray(8));
          controller.close();
        };
      },
    }))));
    const put = vi.spyOn(files, 'put');
    const arrived = text(unpackBytes(URL_OF));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(put).not.toHaveBeenCalled();
    finish();
    expect(await arrived).toBe('all of it');
    await vi.waitFor(async () => expect(await kept.get(URL_OF)?.clone().text()).toBe('all of it'));
  });

  it('are downloaded again if the kept copy is cut short', async () => {
    serve('contents');
    await unpackBytes(URL_OF);
    await vi.waitFor(() => expect(kept.has(URL_OF)).toBe(true));
    kept.set(URL_OF, new Response('cont', { headers: kept.get(URL_OF)?.headers ?? {} }));
    expect(await text(unpackBytes(URL_OF))).toBe('contents');
    expect(downloads).toHaveLength(2);
  });

  it('are downloaded once more, past the browser’s cache, if that has them in the form of an older version', async () => {
    served.set(`${URL_OF}.bin`, () => Promise.resolve(new Response((modes.at(-1) === 'reload' ? zstdCompressSync : gzipSync)('contents'))));
    expect(await text(unpackBytes(URL_OF))).toBe('contents');
    expect(modes).toEqual([undefined, 'reload']);
    await vi.waitFor(async () => expect(await kept.get(URL_OF)?.clone().text()).toBe('contents'));
  });

  it('still arrive when there is no room to keep them, or nowhere to', async () => {
    serve('contents');
    room = false;
    expect(await text(unpackBytes(URL_OF))).toBe('contents');
    vi.stubGlobal('caches', { open: () => Promise.reject(new DOMException('no', 'SecurityError')) });
    expect(await text(unpackBytes(URL_OF))).toBe('contents');
    vi.stubGlobal('caches', undefined);
    expect(await text(unpackBytes(URL_OF))).toBe('contents');
    expect(kept.size).toBe(0);
  });

  it('are not kept when the download breaks off', async () => {
    serve('contents'.repeat(1000), -1);
    await expect(unpackBytes(URL_OF)).rejects.toBeInstanceOf(Error);
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(kept.size).toBe(0);
  });

  it('are known by their names, and to be there or not without opening them', async () => {
    const [clang, folder] = ['llvm.core.wasm', 'usr'].map(tool);
    expect([clang, folder]).toEqual([expect.stringMatching(/^https:\/\/site\.test\/clang\/[\w.-]+\/llvm\.core\.wasm$/), expect.stringMatching(/\/usr-[\da-f]{16}\.bundle$/)]);
    kept.set(clang, new Response('x'));
    expect([await areKept([clang]), await areKept([clang, folder]), await areKept([])]).toEqual([true, false, true]);
    vi.stubGlobal('caches', undefined);
    expect(await areKept([clang])).toBe(false);
  });

  it('are asked for again while they are missing, and not from the browser’s cache', async () => {
    vi.useFakeTimers({ toFake: ['setTimeout'] });
    const arrived = text(unpackBytes(URL_OF));
    await vi.advanceTimersByTimeAsync(3000);
    expect(modes).toEqual([undefined, 'reload', 'reload']);
    serve('contents');
    await vi.advanceTimersByTimeAsync(1000);
    expect(await arrived).toBe('contents');
    expect(modes).toHaveLength(4);
  });

  it('say why they are missing, after about 15 seconds or at once without a connection', async () => {
    vi.useFakeTimers({ toFake: ['setTimeout'] });
    const missing = expect(unpackBytes(URL_OF)).rejects.toThrow('could not download https://site.test/tool.wasm.bin (HTTP 404)');
    await vi.advanceTimersByTimeAsync(15_400);
    expect(modes).toHaveLength(5);
    await vi.advanceTimersByTimeAsync(100);
    await missing;
    expect(modes).toHaveLength(6);
    served.set(`${URL_OF}.bin`, () => Promise.reject(new TypeError('Failed to fetch')));
    await expect(unpackBytes(URL_OF)).rejects.toThrow('couldn’t download the compiler. Check your connection, then try again.');
  });
});
