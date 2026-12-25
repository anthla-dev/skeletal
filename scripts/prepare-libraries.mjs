import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { download } from './download.ts';
import { pack } from './pack.ts';

const clang = JSON.parse(readFileSync(join('node_modules', '@yowasp', 'clang', 'package.json'), 'utf8')).version;
const out = join('public', 'clang', clang);

const SETS = {
  plain: {
    url: 'https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-32/wasi-sysroot-32.0.tar.gz',
    sha256: 'f2537f6e5804f7f24e32dd140e9371e9670a9fd2646b6a813ddb896b29954b12',
    folder: 'wasi-sysroot-32.0/lib/wasm32-wasip1/',
    libraries: ['libc++.a', 'libc++abi.a'],
  },
  exceptions: {
    url: 'https://github.com/WebAssembly/wasi-sdk/releases/download/wasi-sdk-34/wasi-sysroot-34.0.tar.gz',
    sha256: '9d813544eeebe38b7b8f2244ed591de46b6db812c6dd1a257ff9f0d2a905a2be',
    folder: 'wasi-sysroot-34.0/lib/wasm32-wasip1/eh/',
    libraries: ['libc++.a', 'libc++abi.a', 'libunwind.a'],
  },
};
const STRIP = ['--strip-debug', 'library.a', '-o', '-'];
const RUNTIME = 'exceptions.o';
const runtimeSource = readFileSync(join('src', 'workers', 'exceptions.cpp'), 'utf8');
const RUNTIME_FLAGS = ['-c', '-O2', '-std=c++23', ...JSON.parse(readFileSync(join('src', 'core', 'exceptions.flags.json'), 'utf8'))];

const named = (name, ...parts) =>
  name.replace(/\.\w+$/, `-${createHash('sha256').update([clang, ...parts].join('\0')).digest('hex').slice(0, 16)}$&`);
const manifest = Object.fromEntries(Object.entries(SETS).map(([set, { sha256, folder, libraries }]) =>
  [set, Object.fromEntries(libraries.map((name) => [name, named(name, sha256, folder, ...STRIP)]))]));
manifest.exceptions[RUNTIME] = named(RUNTIME, ...RUNTIME_FLAGS, runtimeSource);

const packed = (name) => join(out, `${name}.bin`);

async function llvm(tool, args, inputs) {
  const { commands } = await import('@yowasp/clang');
  let log = '';
  const sink = (bytes) => { if (bytes) log += Buffer.from(bytes).toString(); };
  const made = await commands[tool](args, inputs, { stdout: sink, stderr: sink })
    .catch((err) => { throw new Error(`${tool} ${args.join(' ')} failed: ${err}\n${log}`, { cause: err }); });
  if (log.trim()) throw new Error(`${tool} ${args.join(' ')} printed:\n${log}`);
  return made;
}

mkdirSync(out, { recursive: true });
for (const [set, { url, sha256, folder, libraries }] of Object.entries(SETS)) {
  if (libraries.every((name) => existsSync(packed(manifest[set][name])))) continue;
  const work = mkdtempSync(join(tmpdir(), 'wasi-sysroot-'));
  writeFileSync(join(work, 'sysroot.tar.gz'), await download(url, sha256));
  execFileSync('tar', ['-xzf', 'sysroot.tar.gz', ...libraries.map((name) => folder + name)], { cwd: work });
  for (const name of libraries) {
    const made = await llvm('strip', STRIP, { 'library.a': readFileSync(join(work, folder, name)) });
    await pack(packed(manifest[set][name]), made['-']);
  }
  rmSync(work, { recursive: true });
}
if (!existsSync(packed(manifest.exceptions[RUNTIME]))) {
  const made = await llvm('clang++', ['exceptions.cpp', '-o', RUNTIME, ...RUNTIME_FLAGS], { 'exceptions.cpp': runtimeSource });
  await pack(packed(manifest.exceptions[RUNTIME]), made[RUNTIME]);
}

const keep = new Set(Object.values(manifest).flatMap((files) => Object.values(files)).map((name) => `${name}.bin`));
for (const old of readdirSync(out)) if (/^(lib|exceptions-).*\.bin$/.test(old) && !keep.has(old)) rmSync(join(out, old));
copyFileSync(join('node_modules', '@decompme', 'clangd-wasm-core', 'dist', 'LLVM-LICENSE.txt'), join(out, 'LLVM-LICENSE.txt'));
writeFileSync(join(out, 'libraries.json'), JSON.stringify(manifest));
console.log(`libraries ready in ${out}`);
