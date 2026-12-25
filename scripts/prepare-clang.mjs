import { createHash } from 'node:crypto';
import { copyFileSync, existsSync, mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { bitsetHeader } from './bitset.ts';
import { pack } from './pack.ts';

const pkg = join('node_modules', '@yowasp', 'clang');
const version = JSON.parse(readFileSync(join(pkg, 'package.json'), 'utf8')).version;
const root = join('public', 'clang');
const out = join(root, version);
const packing = [];

if (existsSync(root)) {
  for (const old of readdirSync(root)) if (old !== version) rmSync(join(root, old), { recursive: true, force: true });
}
mkdirSync(out, { recursive: true });
copyFileSync(join(pkg, 'gen', 'bundle.js'), join(out, 'bundle.js'));
copyFileSync(join('node_modules', 'zstddec', 'LICENSE'), join(out, 'ZSTD-LICENSE.txt'));
for (const f of ['llvm.core.wasm', 'llvm.core2.wasm', 'llvm.core3.wasm', 'llvm.core4.wasm', 'llvm-resources.tar']) {
  const dst = join(out, `${f}.bin`);
  if (!existsSync(dst)) packing.push(pack(dst, readFileSync(join(pkg, 'gen', f))));
}

const STANDARDS = ['c++20', 'c++23'];
const EXCEPTION_FLAGS = JSON.parse(readFileSync(join('src', 'core', 'exceptions.flags.json'), 'utf8'));
const pchFlags = (exceptions) => ['-O2', ...exceptions, '-I.', '-fpch-instantiate-templates', '-Xclang', '-fno-pch-timestamp'];
const HEADERS = STANDARDS.flatMap((std) => [
  { key: std, std, flags: pchFlags(['-fno-exceptions']) },
  { key: `${std} with exceptions`, std, flags: pchFlags(EXCEPTION_FLAGS) },
]);
const header = readFileSync(join('src', 'workers', 'stdc++.h'), 'utf8');
const bitset = bitsetHeader();
const pchName = ({ key, std, flags }) => {
  const hash = createHash('sha256').update([version, std, ...flags, header, bitset].join('\0')).digest('hex').slice(0, 16);
  return `stdc++-${key.replaceAll(' ', '-')}-${hash}.pch`;
};
const files = Object.fromEntries(HEADERS.map((made) => [made.key, pchName(made)]));
const RUNTIME_FLAGS = JSON.parse(readFileSync(join('src', 'workers', 'fast-io.flags.json'), 'utf8'));
const runtimeSource = readFileSync(join('src', 'workers', 'fast-io.cpp'), 'utf8');
const runtimeName = `fast-io-${createHash('sha256').update([version, ...RUNTIME_FLAGS, runtimeSource].join('\0')).digest('hex').slice(0, 16)}.o`;
const manifestPath = join(out, 'pch.json');
const manifest = existsSync(manifestPath) ? JSON.parse(readFileSync(manifestPath, 'utf8')) : null;
const fresh = JSON.stringify(manifest?.files) === JSON.stringify(files)
  && manifest?.runtime === runtimeName
  && [...Object.values(files), runtimeName].every((f) => existsSync(join(out, `${f}.bin`)));

if (!fresh) {
  const { runClang } = await import('@yowasp/clang');
  for (const { key, std, flags } of HEADERS) {
    if (existsSync(join(out, `${files[key]}.bin`))) continue;
    const started = Date.now();
    let log = '';
    const sink = (bytes) => { if (bytes) log += Buffer.from(bytes).toString(); };
    let built;
    try {
      built = await runClang(
        ['clang++', '-x', 'c++-header', 'bits/stdc++.h', '-o', 'out.pch', `-std=${std}`, ...flags],
        { bits: { 'stdc++.h': header }, bitset },
        { stdout: sink, stderr: sink },
      );
    } catch (err) {
      throw new Error(`precompiling bits/stdc++.h for ${key} failed: ${err}\n${log}`, { cause: err });
    }
    packing.push(pack(join(out, `${files[key]}.bin`), built['out.pch']));
    console.log(`precompiled bits/stdc++.h for ${key} in ${((Date.now() - started) / 1000).toFixed(0)} s`);
  }
  let log = '';
  const sink = (bytes) => { if (bytes) log += Buffer.from(bytes).toString(); };
  let built;
  try {
    built = await runClang(['clang++', 'fast-io.cpp', '-o', 'fast-io.o', ...RUNTIME_FLAGS], { 'fast-io.cpp': runtimeSource }, { stdout: sink, stderr: sink });
  } catch (err) {
    throw new Error(`compiling src/workers/fast-io.cpp failed: ${err}\n${log}`, { cause: err });
  }
  if (log.trim()) throw new Error(`compiling src/workers/fast-io.cpp printed:\n${log}`);
  packing.push(pack(join(out, `${runtimeName}.bin`), built['fast-io.o']));
  await Promise.all(packing);
  const keep = new Set([...Object.values(files), runtimeName].map((f) => `${f}.bin`));
  for (const old of readdirSync(out)) if (/^(stdc\+\+-.*\.pch|fast-io-.*\.o)\.bin$/.test(old) && !keep.has(old)) rmSync(join(out, old));
  writeFileSync(manifestPath, JSON.stringify({ files, runtime: runtimeName }));
}
await Promise.all(packing);
console.log(`clang ${version} ready in ${out}`);
