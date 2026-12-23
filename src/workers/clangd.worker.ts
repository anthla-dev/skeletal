import STDCXX_H from './stdc++.h?raw';
import { CLANGD_DIR, frameReader, isHeader, type LspMessage } from '../core/lsp';
import type { ClangdMessage, ClangdRequest } from '../core/protocol';
import { readTar } from '../core/tar';
import { post } from './wasi';

interface FileSystem {
  init: (input: () => null, output: (byte: number) => void, error: (byte: number) => void) => void;
  mkdirTree: (path: string) => void;
  writeFile: (path: string, data: string | Uint8Array) => void;
}

type Factory = (module: Record<string, unknown>) => Promise<unknown>;

const ARGS = ['--background-index=false', '--log=error', '--pch-storage=memory', '-j=2', '--header-insertion=never', '--clang-tidy=false', '--limit-results=100'];

const origin = self.location.origin;
const base = new URL(`${import.meta.env.BASE_URL}clangd/${__CLANGD_VERSION__}/`, origin).href;
const clangBase = new URL(`${import.meta.env.BASE_URL}clang/${__CLANG_VERSION__}/`, origin).href;
const send = (message: ClangdMessage) => post(message);

const inbox: LspMessage[] = [];

self.onmessage = (e: MessageEvent<ClangdRequest>) => {
  if (e.data.type === 'lsp') inbox.push(e.data.message);
};

async function gunzip(url: string): Promise<Uint8Array> {
  const res = await fetch(url);
  if (!res.ok || !res.body) throw new Error(`could not download ${url} (HTTP ${res.status})`);
  return new Uint8Array(await new Response(res.body.pipeThrough(new DecompressionStream('gzip') as never)).arrayBuffer());
}

function writeAll(fs: FileSystem, files: [string, Uint8Array | string][]) {
  const made = new Set<string>();
  for (const [path, data] of files) {
    const dir = path.slice(0, path.lastIndexOf('/'));
    if (!made.has(dir)) {
      fs.mkdirTree(dir);
      made.add(dir);
    }
    fs.writeFile(path, data);
  }
}

async function boot() {
  const [tar, wasm, glue] = await Promise.all([
    gunzip(`${clangBase}llvm-resources.tar.bin`),
    gunzip(`${base}clangd.wasm.bin`),
    import(`${base}clangd.mjs`) as Promise<{ default: Factory }>,
  ]);
  const wasmUrl = URL.createObjectURL(new Blob([wasm as BlobPart], { type: 'application/wasm' }));
  const headers = readTar(tar, isHeader).map(([name, data]): [string, Uint8Array] => [`/usr/${name}`, data]);
  const output = frameReader((message) => send({ type: 'lsp', message }));
  await glue.default({
    messageBuf: inbox,
    arguments: ARGS,
    mainScriptUrlOrBlob: `${base}clangd.js`,
    locateFile: (path: string) => (path.endsWith('.wasm') ? wasmUrl : `${base}${path}`),
    print: () => {},
    printErr: () => {},
    preRun: [(module: { FS: FileSystem }) => {
      module.FS.init(() => null, output, () => {});
      writeAll(module.FS, [...headers, [`${CLANGD_DIR}/bits/stdc++.h`, STDCXX_H]]);
    }],
  });
  URL.revokeObjectURL(wasmUrl);
}

boot().catch((err: unknown) => send({ type: 'failed', message: String((err as Error)?.message ?? err) }));
