import { createHash, randomBytes } from 'node:crypto';
import { constants, zstdCompressSync } from 'node:zlib';
import { describe, expect, it } from 'vitest';
import { unzstd } from '../src/workers/zstd';

const packed = (contents: Uint8Array | string) => Uint8Array.from(zstdCompressSync(contents, { params: { [constants.ZSTD_c_windowLog]: 23 } }));

function unpacked(file: Uint8Array<ArrayBuffer>, chunk = file.length): Promise<ArrayBuffer> {
  const pieces = new ReadableStream<Uint8Array<ArrayBuffer>>({
    start(controller) {
      for (let at = 0; at < file.length; at += chunk) controller.enqueue(file.slice(at, at + chunk));
      controller.close();
    },
  });
  return new Response(pieces.pipeThrough(unzstd(__ZSTD__) as TransformStream<Uint8Array<ArrayBuffer>, Uint8Array<ArrayBuffer>>)).arrayBuffer();
}

const hash = (contents: ArrayBuffer | Uint8Array) => createHash('sha256').update(new Uint8Array(contents)).digest('hex');

const text = 'a line that comes again\n'.repeat(2_000_000);
const noise = randomBytes(3_000_000);
const CONTENTS = { 'an empty file': '', 'one byte': 'x', 'a long text': text, noise, both: Buffer.concat([noise, Buffer.from(text), noise]) };

describe('unpacking in the browser', () => {
  it.each(Object.entries(CONTENTS))('gives back %s', async (_, contents) => {
    const file = packed(contents);
    expect(hash(await unpacked(file))).toBe(hash(Buffer.from(contents)));
    expect(hash(await unpacked(file, 1000))).toBe(hash(Buffer.from(contents)));
  });

  it('gives back a file that arrives byte by byte', async () => {
    const contents = Buffer.concat([noise.subarray(0, 20_000), Buffer.from(text.slice(0, 500_000))]);
    expect(hash(await unpacked(packed(contents), 1))).toBe(hash(contents));
  });

  it('notices a file that is cut short, damaged, or followed by something else', async () => {
    const file = packed(noise);
    await expect(unpacked(file.slice(0, -1))).rejects.toThrow('a downloaded file is cut short');
    await expect(unpacked(file.slice(0, 100_000))).rejects.toThrow('a downloaded file is cut short');
    const damaged = file.slice();
    damaged[4] = 0xff;
    await expect(unpacked(damaged)).rejects.toThrow('a downloaded file is damaged');
    await expect(unpacked(Uint8Array.from([...file, 1, 2, 3, 4, 5, 6]))).rejects.toThrow('a downloaded file is damaged');
  });
});
