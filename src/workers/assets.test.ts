import { beforeEach, describe, expect, it, vi } from 'vitest';

const served = new Map<string, () => Promise<Response>>();
const downloads: string[] = [];
const modes: (RequestCache | undefined)[] = [];
const kept = new Map<string, Response>();
let room = true;

const files = {
  match: async (url: string) => kept.get(url)?.clone(),
  delete: async (url: string) => kept.delete(url),
  put: async (url: string, file: Response) => {
    const bytes = await file.arrayBuffer();
    if (!room) throw new DOMException('full', 'QuotaExceededError');
    kept.set(url, new Response(bytes, { headers: file.headers }));
  },
};

vi.stubGlobal('self', { location: { origin: 'https://site.test' } });
vi.stubGlobal('fetch', async (url: string, init?: RequestInit) => {
  downloads.push(url);
  modes.push(init?.cache);
  return (served.get(url) ?? (() => Promise.resolve(new Response('', { status: 404 }))))();
});
const { unpack, unpackBytes } = await import('./assets');

const URL_OF = 'https://site.test/tool.wasm';
const text = async (bytes: Promise<Uint8Array>) => new TextDecoder().decode(await bytes);
const gzip = async (contents: string) => new Uint8Array(await new Response(new Blob([contents]).stream().pipeThrough(new CompressionStream('gzip'))).arrayBuffer());
const serve = (body: BodyInit) => served.set(`${URL_OF}.bin`, () => Promise.resolve(new Response(body)));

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
    serve(await gzip('contents'));
    expect(await text(unpackBytes(URL_OF))).toBe('contents');
    await vi.waitFor(() => expect(kept.has(URL_OF)).toBe(true));
    expect(await text(unpackBytes(URL_OF))).toBe('contents');
    expect(downloads).toEqual([`${URL_OF}.bin`]);
  });

  it('are kept with the type that the browser needs to compile them', async () => {
    serve(await gzip('contents'));
    const type = (file: Response) => Promise.resolve(file.headers.get('content-type'));
    expect(await unpack(URL_OF, type, { 'content-type': 'application/wasm' })).toBe('application/wasm');
    await vi.waitFor(() => expect(kept.has(URL_OF)).toBe(true));
    expect(await unpack(URL_OF, type)).toBe('application/wasm');
  });

  it('are downloaded again if the kept copy is damaged', async () => {
    serve('good');
    kept.set(URL_OF, new Response('bad'));
    const read = vi.fn<(file: Response) => Promise<string>>(async (file) => {
      const contents = await file.text();
      if (contents === 'bad') throw new Error('damaged');
      return contents;
    });
    expect(await unpack(URL_OF, read)).toBe('good');
    expect(read).toHaveBeenCalledTimes(2);
    await vi.waitFor(async () => expect(await kept.get(URL_OF)?.clone().text()).toBe('good'));
  });

  it('are kept only once they have arrived whole', async () => {
    let finish = () => {};
    serve(new ReadableStream<Uint8Array>({
      start(controller) {
        controller.enqueue(new TextEncoder().encode('first half, '));
        finish = () => {
          controller.enqueue(new TextEncoder().encode('second half'));
          controller.close();
        };
      },
    }));
    const put = vi.spyOn(files, 'put');
    const arrived = text(unpackBytes(URL_OF));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(put).not.toHaveBeenCalled();
    finish();
    expect(await arrived).toBe('first half, second half');
    await vi.waitFor(async () => expect(await kept.get(URL_OF)?.clone().text()).toBe('first half, second half'));
  });

  it('are downloaded again if the kept copy is cut short', async () => {
    serve('contents');
    await unpackBytes(URL_OF);
    await vi.waitFor(() => expect(kept.has(URL_OF)).toBe(true));
    kept.set(URL_OF, new Response('cont', { headers: kept.get(URL_OF)?.headers ?? {} }));
    expect(await text(unpackBytes(URL_OF))).toBe('contents');
    expect(downloads).toHaveLength(2);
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
    const whole = await gzip('contents'.repeat(1000));
    serve(whole.subarray(0, whole.length - 12));
    await expect(unpackBytes(URL_OF)).rejects.toBeInstanceOf(Error);
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(kept.size).toBe(0);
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
