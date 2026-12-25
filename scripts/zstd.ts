import { readFileSync } from 'node:fs';
import { join } from 'node:path';

const DECODER = join('node_modules', 'zstddec', 'dist', 'zstddec-stream.mjs');

export function zstdDecoder(): string {
  const [, wasm] = /\nconst wasm = "([\w+/=]+)";\n/.exec(readFileSync(DECODER, 'utf8')) ?? [];
  if (!wasm) throw new Error(`${DECODER} isn’t what scripts/zstd.ts expects; find the WebAssembly in it again`);
  return wasm;
}
