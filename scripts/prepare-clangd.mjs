import { gzipSync } from 'node:zlib';
import { existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, statSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';

const pkg = join('node_modules', '@decompme', 'clangd-wasm-core');
const version = JSON.parse(readFileSync(join(pkg, 'package.json'), 'utf8')).version;
const root = join('public', 'clangd');
const out = join(root, version);
const LIMIT = 25 * 1024 * 1024;

if (existsSync(root)) {
  for (const old of readdirSync(root)) if (old !== version) rmSync(join(root, old), { recursive: true, force: true });
}
mkdirSync(out, { recursive: true });

const glue = readFileSync(join(pkg, 'dist', 'clangd.js'), 'utf8');
writeFileSync(join(out, 'clangd.js'), glue);
writeFileSync(join(out, 'clangd.mjs'), `${glue}\nexport default createClangdModule;\n`);
writeFileSync(join(out, 'LLVM-LICENSE.txt'), readFileSync(join(pkg, 'dist', 'LLVM-LICENSE.txt')));

const wasm = join(out, 'clangd.wasm.bin');
if (!existsSync(wasm)) {
  writeFileSync(`${wasm}.tmp`, gzipSync(readFileSync(join(pkg, 'dist', 'clangd.wasm')), { level: 9 }));
  renameSync(`${wasm}.tmp`, wasm);
}
const size = statSync(wasm).size;
if (size >= LIMIT) throw new Error(`${wasm} is ${(size / 2 ** 20).toFixed(1)} MiB; Cloudflare allows < 25 MiB per static file`);
console.log(`clangd ${version} ready in ${out}`);
