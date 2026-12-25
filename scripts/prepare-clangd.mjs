import { existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { pack } from './pack.ts';

const pkg = join('node_modules', '@decompme', 'clangd-wasm-core');
const version = JSON.parse(readFileSync(join(pkg, 'package.json'), 'utf8')).version;
const root = join('public', 'clangd');
const out = join(root, version);

if (existsSync(root)) {
  for (const old of readdirSync(root)) if (old !== version) rmSync(join(root, old), { recursive: true, force: true });
}
mkdirSync(out, { recursive: true });

const glue = readFileSync(join(pkg, 'dist', 'clangd.js'), 'utf8');
writeFileSync(join(out, 'clangd.js'), glue);
writeFileSync(join(out, 'clangd.mjs'), `${glue}\nexport default createClangdModule;\n`);
writeFileSync(join(out, 'LLVM-LICENSE.txt'), readFileSync(join(pkg, 'dist', 'LLVM-LICENSE.txt')));

const wasm = join(out, 'clangd.wasm.bin');
if (!existsSync(wasm)) await pack(wasm, readFileSync(join(pkg, 'dist', 'clangd.wasm')));
console.log(`clangd ${version} ready in ${out}`);
