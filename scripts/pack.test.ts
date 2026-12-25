import { createHash, randomBytes } from 'node:crypto';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { afterAll, beforeAll, describe, expect, it, vi } from 'vitest';
import { unzstd } from '../src/workers/zstd';
import { pack } from './pack';
import { zstdDecoder } from './zstd';

let folder = '';

beforeAll(() => {
  folder = mkdtempSync(join(tmpdir(), 'pack-'));
});

afterAll(() => rmSync(folder, { recursive: true }));

async function packed(contents: Uint8Array | string): Promise<Uint8Array<ArrayBuffer>> {
  const target = join(folder, 'file');
  await pack(target, contents);
  return Uint8Array.from(readFileSync(target));
}

function unpacked(file: Uint8Array<ArrayBuffer>, chunk = file.length): Promise<ArrayBuffer> {
  const pieces = new ReadableStream<Uint8Array<ArrayBuffer>>({
    start(controller) {
      for (let at = 0; at < file.length; at += chunk) controller.enqueue(file.slice(at, at + chunk));
      controller.close();
    },
  });
  return new Response(pieces.pipeThrough(unzstd(zstdDecoder()) as TransformStream<Uint8Array<ArrayBuffer>, Uint8Array<ArrayBuffer>>)).arrayBuffer();
}

const hash = (contents: ArrayBuffer | Uint8Array) => createHash('sha256').update(new Uint8Array(contents)).digest('hex');

const text = 'a line that comes again\n'.repeat(2_000_000);
const noise = randomBytes(3_000_000);
const CONTENTS = { 'an empty file': '', 'one byte': 'x', 'a long text': text, noise, both: Buffer.concat([noise, Buffer.from(text), noise]) };

describe('packing for the browser', () => {
  it.each(Object.entries(CONTENTS))('gives back %s', async (_, contents) => {
    const file = await packed(contents);
    expect(hash(await unpacked(file))).toBe(hash(Buffer.from(contents)));
    expect(hash(await unpacked(file, 1000))).toBe(hash(Buffer.from(contents)));
  });

  it('gives back a file that arrives byte by byte', async () => {
    const contents = Buffer.concat([noise.subarray(0, 20_000), Buffer.from(text.slice(0, 500_000))]);
    expect(hash(await unpacked(await packed(contents), 1))).toBe(hash(contents));
  });

  it('notices a file that is cut short, damaged, or followed by something else', async () => {
    const file = await packed(noise);
    await expect(unpacked(file.slice(0, -1))).rejects.toThrow('a downloaded file is cut short');
    await expect(unpacked(file.slice(0, 100_000))).rejects.toThrow('a downloaded file is cut short');
    const damaged = file.slice();
    damaged[4] = 0xff;
    await expect(unpacked(damaged)).rejects.toThrow('a downloaded file is damaged');
    await expect(unpacked(Uint8Array.from([...file, 1, 2, 3, 4, 5, 6]))).rejects.toThrow('a downloaded file is damaged');
  });

  it('refuses a file that Cloudflare Pages wouldn’t take', async () => {
    vi.stubEnv('CI', '');
    vi.resetModules();
    const quick = await import('./pack');
    vi.unstubAllEnvs();
    await expect(quick.pack(join(folder, 'large'), randomBytes(26 * 1024 * 1024))).rejects.toThrow('large is 26.0 MiB; Cloudflare Pages allows < 25 MiB per file');
  });
});
