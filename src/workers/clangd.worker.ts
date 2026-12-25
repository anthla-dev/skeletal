import STDCXX_H from './stdc++.h?raw';
import { fileText, hasFile, type Files } from '../core/files';
import { CLANGD_DIR, frameReader, isHeader, type LspMessage } from '../core/lsp';
import type { ClangdMessage, ClangdRequest } from '../core/protocol';
import { readTar } from '../core/tar';
import { GCC_HEADERS } from '../core/toolchain';
import { CLANGD_FILES, CLANG_FILES, NO_DOWNLOAD, pbdsHeaders, unpackBytes, type Folder } from './assets';
import { post } from './post';

interface FileSystem {
  init: (input: () => null, output: (byte: number) => void, error: (byte: number) => void) => void;
  mkdirTree: (path: string) => void;
  writeFile: (path: string, data: string | Uint8Array) => void;
  unlink: (path: string) => void;
}

type Factory = (module: Record<string, unknown>) => Promise<unknown>;

const loadGlue = (): Promise<{ default: Factory }> => import(`${CLANGD_FILES}clangd.mjs`).catch(() => Promise.reject(new Error(NO_DOWNLOAD)));

const ARGS = ['--background-index=false', '--log=error', '--pch-storage=memory', '-j=2', '--header-insertion=never', '--clang-tidy=false', '--limit-results=100'];

const send = (message: ClangdMessage) => post(message);

const inbox: LspMessage[] = [];
let disk: FileSystem | null = null;
let wanted: Files = {};
let written: Files = {};

function writeIncluded() {
  if (!disk) return;
  for (const name of Object.keys(written)) if (!hasFile(wanted, name)) disk.unlink(`${CLANGD_DIR}/${name}`);
  for (const [name, text] of Object.entries(wanted)) if (text !== fileText(written, name)) disk.writeFile(`${CLANGD_DIR}/${name}`, text);
  written = wanted;
}

self.onmessage = (e: MessageEvent<ClangdRequest>) => {
  if (e.data.type === 'lsp') inbox.push(e.data.message);
  else {
    wanted = e.data.files;
    writeIncluded();
  }
};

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

const inFolder = (path: string, folder: Folder): [string, string][] =>
  Object.entries(folder).flatMap(([name, entry]) => (typeof entry === 'string' ? [[`${path}/${name}`, entry]] : inFolder(`${path}/${name}`, entry)));

async function boot() {
  const [tar, pbds, wasm, glue] = await Promise.all([
    unpackBytes(`${CLANG_FILES}llvm-resources.tar`),
    pbdsHeaders(),
    unpackBytes(`${CLANGD_FILES}clangd.wasm`),
    loadGlue(),
  ]);
  const wasmUrl = URL.createObjectURL(new Blob([wasm], { type: 'application/wasm' }));
  const headers = readTar(tar, isHeader).map(([name, data]): [string, Uint8Array] => [`/usr/${name}`, data]);
  const output = frameReader((message) => send({ type: 'lsp', message }));
  await glue.default({
    messageBuf: inbox,
    arguments: ARGS,
    mainScriptUrlOrBlob: `${CLANGD_FILES}clangd.js`,
    locateFile: (path: string) => (path.endsWith('.wasm') ? wasmUrl : `${CLANGD_FILES}${path}`),
    print: () => {},
    printErr: () => {},
    preRun: [(module: { FS: FileSystem }) => {
      module.FS.init(() => null, output, () => {});
      writeAll(module.FS, [...headers, ['/usr/include/c++/v1/bitset', __BITSET_H__], [`${CLANGD_DIR}/bits/stdc++.h`, STDCXX_H], ...inFolder(`${CLANGD_DIR}/${GCC_HEADERS}`, pbds)]);
      disk = module.FS;
      writeIncluded();
    }],
  });
  URL.revokeObjectURL(wasmUrl);
}

boot().catch((err: unknown) => send({ type: 'failed', message: String((err as Error)?.message ?? err) }));
