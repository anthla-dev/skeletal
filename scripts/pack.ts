import { renameSync, writeFileSync } from 'node:fs';
import { promisify } from 'node:util';
import { constants, zstdCompress } from 'node:zlib';

const LEVEL = process.env.CI ? 19 : 9;
const WINDOW = 23;
const LARGEST = 25 * 1024 * 1024;

const compress = promisify(zstdCompress);

export async function pack(target: string, contents: Uint8Array | string) {
  const packed = await compress(contents, { params: { [constants.ZSTD_c_compressionLevel]: LEVEL, [constants.ZSTD_c_windowLog]: WINDOW } });
  if (packed.length >= LARGEST) throw new Error(`${target} is ${(packed.length / 2 ** 20).toFixed(1)} MiB; Cloudflare Pages allows < 25 MiB per file`);
  writeFileSync(`${target}.tmp`, packed);
  renameSync(`${target}.tmp`, target);
}
