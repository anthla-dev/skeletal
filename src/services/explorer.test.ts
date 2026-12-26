import { afterEach, describe, expect, it, vi } from 'vitest';
import { compileUrl, send } from './explorer';

const respond = (status: number, body: string, headers: Record<string, string> = {}) =>
  vi.fn<typeof fetch>(async () => new Response(body, { status, headers }));

afterEach(() => vi.unstubAllGlobals());

describe('the Compiler Explorer client', () => {
  it('posts JSON to Compiler Explorer without cookies or a referrer, and hands back what it says', async () => {
    const fetch = respond(200, '{"code":0}');
    vi.stubGlobal('fetch', fetch);
    expect(await send('g142', '{"source":"x"}').reply).toEqual({ status: 200, text: '{"code":0}' });
    const [url, init] = fetch.mock.calls[0] as unknown as [string, RequestInit];
    expect([url, compileUrl('g142')]).toEqual(['https://godbolt.org/api/compiler/g142/compile', url]);
    expect(init).toMatchObject({
      method: 'POST',
      headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
      body: '{"source":"x"}',
      credentials: 'omit',
      referrerPolicy: 'no-referrer',
    });
  });

  it('says how long to wait instead of what a refusal says', async () => {
    vi.stubGlobal('fetch', respond(429, 'nope', { 'Retry-After': '7' }));
    expect(await send('g142', '{}').reply).toEqual({ status: 429, text: '7' });
    vi.stubGlobal('fetch', respond(502, 'nope'));
    expect(await send('g142', '{}').reply).toEqual({ status: 502, text: '' });
  });

  it('answers when the site can’t be reached, or breaks off', async () => {
    vi.stubGlobal('fetch', vi.fn(async () => { throw new TypeError('Failed to fetch'); }));
    expect(await send('g142', '{}').reply).toEqual({ status: 0, text: '' });
    const breaksOff = new ReadableStream({ start: (controller) => controller.error(new TypeError('terminated')) });
    vi.stubGlobal('fetch', vi.fn(async () => new Response(breaksOff)));
    expect(await send('g142', '{}').reply).toEqual({ status: 200, text: '' });
  });

  it('stops the request when cancelled', async () => {
    vi.stubGlobal('fetch', vi.fn((_url: string, init: RequestInit) => new Promise((_resolve, reject) => {
      init.signal!.addEventListener('abort', () => reject(new DOMException('aborted', 'AbortError')));
    })));
    const question = send('g142', '{}');
    question.cancel();
    expect(await question.reply).toBeNull();
  });
});
