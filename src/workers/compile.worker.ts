import STDCXX_H from '../../cpp/stdc++.h?raw';
import { withPch } from '../core/pch';
import type { CompilerMessage, CompilerRequest } from '../core/protocol';
import { GCC_HEADERS, LIBRARIES, PROGRAM, RUNTIME, hasExceptions, withGccHeaders } from '../core/toolchain';
import { protect, readLog } from '../engine/code';
import { startEngine } from '../engine/start';
import { CLANG_FILES, importOnceThere, pbdsHeaders, unpack, unpackBytes, type Folder } from './assets';
import { post } from './post';

type RunClang = (args: string[], files: Record<string, unknown>, opts: Record<string, unknown>) => Promise<Record<typeof PROGRAM, Uint8Array>>;
const send = (message: CompilerMessage, transfer: Transferable[] = []) => post(message, transfer);

const realFetch = globalThis.fetch.bind(globalThis);
const modules = new Map<string, WebAssembly.Module>();
let resources: ArrayBuffer | null = null;
const TAG = 'x-skeletal-url';
const wasmHeaders = { 'content-type': 'application/wasm' };
const tarHeaders = { 'content-type': 'application/x-tar' };

globalThis.fetch = async (input: RequestInfo | URL, init?: RequestInit) => {
  const url = input instanceof Request ? input.url : String(input);
  if (!url.startsWith(CLANG_FILES) || url.endsWith('.js')) return realFetch(input, init);
  if (url.endsWith('.tar') && resources) return new Response(resources.slice(0), { headers: tarHeaders });
  if (url.endsWith('.tar')) {
    resources = (await unpackBytes(url, init)).buffer;
    send({ type: 'resources', bytes: resources.slice(0) });
    return new Response(resources.slice(0), { headers: tarHeaders });
  }
  return new Response(new Uint8Array(0), { headers: { ...wasmHeaders, [TAG]: url } });
};

const realCompileStreaming = WebAssembly.compileStreaming.bind(WebAssembly);
WebAssembly.compileStreaming = async (source: Response | PromiseLike<Response>) => {
  const res = await source;
  const url = res.headers.get(TAG);
  if (!url) return realCompileStreaming(res);
  const loaded = modules.get(url);
  if (loaded) return loaded;
  const module = await unpack(url, realCompileStreaming, wasmHeaders);
  modules.set(url, module);
  send({ type: 'module', url, module });
  return module;
};

let clang: Promise<{ runClang: RunClang }> | null = null;
const bundleUrl = `${CLANG_FILES}bundle.js`;
const load = () => (clang ??= importOnceThere<{ runClang: RunClang }>(bundleUrl).catch((err: unknown) => { clang = null; throw err; }));

const PCH_WAIT_MS = 3000;

type Precompiled = { bytes: Uint8Array | null; ready: Promise<Uint8Array | null>; waited: boolean };
const precompiled = new Map<string, Precompiled>();

function fetchPch(headers: string): Precompiled {
  const known = precompiled.get(headers);
  if (known) return known;
  const entry: Precompiled = { bytes: null, waited: false, ready: Promise.resolve(null) };
  entry.ready = unpackBytes(`${CLANG_FILES}${__PCH__.files[headers]}`, { priority: 'low' })
    .then((bytes) => (entry.bytes = bytes))
    .catch(() => null);
  precompiled.set(headers, entry);
  return entry;
}

const loadedFiles = new Map<string, Promise<Uint8Array>>();

function loadFile(name: string): Promise<Uint8Array> {
  const known = loadedFiles.get(name);
  if (known) return known;
  const file = unpackBytes(`${CLANG_FILES}${name}`).catch((err: unknown) => {
    loadedFiles.delete(name);
    throw err;
  });
  loadedFiles.set(name, file);
  return file;
}

async function loadFiles(names: Record<string, string>): Promise<Record<string, Uint8Array>> {
  const files = await Promise.all(Object.entries(names).map(async ([name, packed]) => [name, await loadFile(packed)] as const));
  return Object.fromEntries(files);
}

let pbds: Promise<Folder> | null = null;
const loadPbds = () => (pbds ??= pbdsHeaders().catch((err) => { pbds = null; throw err; }));

let toolchainLoaded: Promise<unknown> | null = null;
async function pchFor(headers: string | null, runClang: RunClang): Promise<Uint8Array | null> {
  if (!headers) return null;
  const entry = fetchPch(headers);
  await (toolchainLoaded ??= runClang(['clang++', '--version'], {}, { stdout: null, stderr: null }).catch(() => (toolchainLoaded = null)));
  if (entry.bytes || entry.waited) return entry.bytes;
  entry.waited = true;
  return Promise.race([entry.ready, new Promise<null>((resolve) => setTimeout(() => resolve(null), PCH_WAIT_MS))]);
}

self.onmessage = async (e: MessageEvent<CompilerRequest>) => {
  if (e.data.type === 'init') {
    startEngine(e.data.engine);
    for (const [url, module] of e.data.modules) modules.set(url, module);
    resources = e.data.resources;
    return;
  }
  const { id, source, files, name, check, needsTestlib, needsGccHeaders, precompiled: headersMade } = e.data;
  const t0 = performance.now();
  let dec = new TextDecoder();
  let log = '';
  const sink = (b: Uint8Array | null) => { if (b) log += dec.decode(b, { stream: true }); };
  try {
    const [{ runClang }, prepared, libraries, gcc] = await Promise.all([
      load(),
      loadFiles({ ...(!check && { [RUNTIME]: __PCH__.runtime }), ...(needsTestlib && { 'testlib.h': __HEADERS__['testlib.h'] }) }),
      loadFiles(check ? {} : __LIBRARIES__[hasExceptions(e.data.args) ? 'exceptions' : 'plain']),
      needsGccHeaders ? loadPbds() : null,
    ]);
    send({ type: 'compiling', id });
    const args = gcc ? withGccHeaders(e.data.args) : e.data.args;
    const headers = { 'stdc++.h': STDCXX_H };
    const inputs = { ...files, bitset: __BITSET_H__, [name]: source, ...prepared, [LIBRARIES]: libraries, ...(gcc && { [GCC_HEADERS]: gcc }) };
    const pch = await pchFor(headersMade, runClang);
    const viaPch = pch && await runClang(withPch(args), { ...inputs, bits: { ...headers, 'stdc++.h.pch': pch } }, { stdout: sink, stderr: sink })
      .catch((err: unknown) => {
        if (!readLog(log, []).blamesPrecompiledHeaders) throw err;
        log = '';
        dec = new TextDecoder();
        return null;
      });
    const out = viaPch || await runClang(args, { ...inputs, bits: headers }, { stdout: sink, stderr: sink });
    if (check) {
      send({ type: 'compiled', id, ok: true, program: null, log, ms: Math.round(performance.now() - t0), reason: null });
      return;
    }
    const linked = out[PROGRAM];
    const wasm = protect(linked) ?? linked.slice();
    send({ type: 'compiled', id, ok: true, program: { linked, wasm }, log, ms: Math.round(performance.now() - t0), reason: null }, [linked.buffer, wasm.buffer]);
  } catch (err) {
    const isExit = typeof (err as { code?: unknown })?.code === 'number';
    const reason = isExit ? null : String((err as Error)?.message ?? err);
    send({ type: 'compiled', id, ok: false, program: null, log, ms: Math.round(performance.now() - t0), reason });
  }
};
