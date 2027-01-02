import { readFileSync } from 'node:fs';
import { gzipSync, zstdCompressSync } from 'node:zlib';
import { beforeEach, describe, expect, it, vi } from 'vitest';

const served = new Map();
const downloads = [];
const modes = [];
const kept = new Map();
const requests = new Map();
let room = true;

const files = {
  keys: async (url) => [...kept.keys()].filter((name) => name === (url ?? name)).map((name) => requests.get(name) ?? new Request(name)),
  match: async (url) => kept.get(url)?.clone(),
  delete: async (url) => kept.delete(url),
  put: async (request, file) => {
    const bytes = await file.arrayBuffer();
    if (!room) throw new DOMException('full', 'QuotaExceededError');
    const { url } = new Request(request);
    requests.set(url, new Request(request));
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
const { areKept, arrivesWithin, fetchModule, keepFile, keepUnpackedModule, tool, unpackBytes, unpackModule } = await import('./assets.js');

const URL_OF = 'https://site.test/tool.wasm';
const WASM = { headers: { 'content-type': 'application/wasm' } };
const MODULE = new Uint8Array([0, 97, 115, 109, 1, 0, 0, 0]);
const text = async (bytes) => new TextDecoder().decode(await bytes);
const contentsOf = async (url) => new Uint8Array(await kept.get(url).clone().arrayBuffer());
const serve = (contents, length) => served.set(`${URL_OF}.bin`, () => Promise.resolve(new Response(zstdCompressSync(contents).subarray(0, length))));

beforeEach(() => {
  served.clear();
  kept.clear();
  requests.clear();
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
    serve(MODULE);
    expect(await unpackModule(URL_OF)).toBeInstanceOf(WebAssembly.Module);
    await vi.waitFor(() => expect(kept.has(URL_OF)).toBe(true));
    expect(await unpackModule(URL_OF)).toBeInstanceOf(WebAssembly.Module);
    expect(downloads).toEqual([`${URL_OF}.bin`]);
  });

  it('are downloaded again if the kept copy is damaged', async () => {
    serve(MODULE);
    kept.set(URL_OF, new Response('bad', WASM));
    expect(await unpackModule(URL_OF)).toBeInstanceOf(WebAssembly.Module);
    await vi.waitFor(async () => expect(await contentsOf(URL_OF)).toEqual(MODULE));
    expect(downloads).toEqual([`${URL_OF}.bin`]);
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
    const [clang, folder] = ['clang.wasm', 'usr'].map(tool);
    expect([clang, folder]).toEqual([expect.stringMatching(/^https:\/\/site\.test\/clang\/[\w.-]+\/clang-[\da-f]{16}\.wasm$/), expect.stringMatching(/\/usr-[\da-f]{16}\.bundle$/)]);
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

describe('a file that a build can do without', () => {
  const packed = zstdCompressSync(Uint8Array.from({ length: 1000 }, (_, i) => i * i >> 3));
  const pause = (ms) => new Promise((resolve) => { setTimeout(resolve, ms); });

  const never = new Promise(() => {});

  async function* pieces(seconds, until) {
    for (let second = 0; second < until; second++) {
      await pause(900);
      yield packed.subarray(second * packed.length / seconds, (second + 1) * packed.length / seconds);
      await pause(100);
    }
    if (until < seconds) await never;
  }

  async function waitFor(url, arrives) {
    const start = performance.now();
    const isThere = await arrivesWithin(6000, url, packed.length, arrives);
    return [isThere, Math.round((performance.now() - start) / 1000)];
  }

  it.each([
    ['is waited for while it comes soon enough', () => new Response(ReadableStream.from(pieces(4, 4))), [true, 4]],
    ['isn’t waited for if it takes too long', () => new Response(ReadableStream.from(pieces(10, 10))), [false, 1]],
    ['isn’t waited for any more once it has stopped coming', () => new Response(ReadableStream.from(pieces(4, 1))), [false, 2]],
    ['is waited for as long as it may take while nothing is known yet', () => never, [false, 6]],
  ])('%s', async (name, answer, waited) => {
    vi.useFakeTimers({ toFake: ['setTimeout', 'performance'] });
    const url = `https://site.test/${name}`;
    served.set(`${url}.bin`, async () => answer());
    const waiting = waitFor(url, unpackBytes(url).then(() => true, () => false));
    await vi.advanceTimersByTimeAsync(20_000);
    expect(await waiting).toEqual(waited);
  });

  it('is there or not without a wait once that is known', async () => {
    for (const isThere of [true, false]) expect(await waitFor(URL_OF, Promise.resolve(isThere))).toEqual([isThere, 0]);
  });
});

describe('a module that is served as it is', () => {
  it('comes from where the browser has it, and from nowhere else while it is good', async () => {
    served.set(URL_OF, async () => new Response(MODULE, WASM));
    expect(await fetchModule(URL_OF)).toBeInstanceOf(WebAssembly.Module);
    expect([downloads, modes]).toEqual([[URL_OF], [undefined]]);
  });

  it('is downloaded again, past the browser’s copies, if it is damaged', async () => {
    kept.set(URL_OF, new Response('bad', WASM));
    served.set(URL_OF, async () => new Response(modes.at(-1) === 'reload' ? MODULE : 'bad', WASM));
    expect(await fetchModule(URL_OF)).toBeInstanceOf(WebAssembly.Module);
    expect([modes, kept.size]).toEqual([[undefined, 'reload'], 0]);
  });

  it('keeps its copy when there is no connection', async () => {
    kept.set(URL_OF, new Response(MODULE, WASM));
    served.set(URL_OF, () => Promise.reject(new TypeError('Failed to fetch')));
    await expect(fetchModule(URL_OF)).rejects.toThrow('couldn’t download the compiler');
    expect(kept.size).toBe(1);
  });

});

describe('a module that a visit without a connection may need', () => {
  const ways = [['as it is served', keepFile, URL_OF, MODULE], ['unpacked', keepUnpackedModule, `${URL_OF}.bin`, zstdCompressSync(MODULE)]];

  it.each(ways)('is kept %s, once, if the browser can keep it', async (_, keep, from, contents) => {
    served.set(from, async () => new Response(contents, WASM));
    vi.stubGlobal('caches', undefined);
    await keep(URL_OF);
    expect(downloads).toEqual([]);
    vi.stubGlobal('caches', { open: async () => files });
    for (let time = 0; time < 2; time++) await keep(URL_OF);
    expect(downloads).toEqual([from]);
    expect(await contentsOf(URL_OF)).toEqual(MODULE);
    expect(kept.get(URL_OF).headers.get('content-type')).toBe('application/wasm');
  });

  it('is kept as it arrived, or Chrome would compile it on every visit once its own copy is gone', async () => {
    const arrived = new Response(MODULE, WASM);
    served.set(URL_OF, async () => arrived);
    const put = vi.spyOn(files, 'put');
    await keepFile(URL_OF);
    expect(put.mock.calls[0][1]).toBe(arrived);
  });

  it.each(ways)('is kept %s again if its copy is cut short, and not from that copy', async (_, keep, from, contents) => {
    served.set(from, async () => kept.get(from)?.clone() ?? new Response(contents, WASM));
    await keep(URL_OF);
    kept.set(URL_OF, new Response(MODULE.slice(0, 4), { headers: kept.get(URL_OF).headers }));
    await keep(URL_OF);
    expect(await contentsOf(URL_OF)).toEqual(MODULE);
    expect(downloads).toEqual([from, from]);
  });
});
