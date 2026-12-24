import STDCXX_H from './stdc++.h?raw';
import { includesPbds, needsTestlib } from '../core/includes';
import { GCC_HEADERS, PROGRAM, RUNTIME, withGccHeaders } from '../core/toolchain';
import { isPchError, pchStandard, withPch } from '../core/pch';
import type { CompilerMessage, CompilerRequest } from '../core/protocol';
import { addStackCheck } from '../core/stackcheck';
import { CLANG_FILES, pbdsHeaders, unpack, unpackBytes } from './assets';
import { post } from './post';

type RunClang = (args: string[], files: Record<string, unknown>, opts: Record<string, unknown>) => Promise<Record<string, Uint8Array>>;
const send = (message: CompilerMessage, transfer: Transferable[] = []) => post(message, transfer);

const realFetch = globalThis.fetch.bind(globalThis);
const modules = new Map<string, WebAssembly.Module>();
let resources: ArrayBuffer | null = null;
const TAG = 'x-skeletal-url';
const wasmHeaders = (url: string) => ({ 'content-type': 'application/wasm', [TAG]: url });
const tarHeaders = { 'content-type': 'application/x-tar' };

globalThis.fetch = async (input: RequestInfo | URL, init?: RequestInit) => {
  const url = input instanceof Request ? input.url : String(input);
  if (!url.startsWith(CLANG_FILES) || url.endsWith('.js')) return realFetch(input, init);
  if (modules.has(url)) return new Response(new Uint8Array(0), { headers: wasmHeaders(url) });
  if (url.endsWith('.tar') && resources) return new Response(resources.slice(0), { headers: tarHeaders });
  if (url.endsWith('.tar')) {
    resources = (await unpackBytes(url, init)).buffer;
    send({ type: 'resources', bytes: resources.slice(0) });
    return new Response(resources.slice(0), { headers: tarHeaders });
  }
  return unpack(url, init, wasmHeaders(url));
};

const realCompileStreaming = WebAssembly.compileStreaming.bind(WebAssembly);
WebAssembly.compileStreaming = async (source: Response | PromiseLike<Response>) => {
  const res = await source;
  const url = res.headers.get(TAG);
  const cached = url ? modules.get(url) : undefined;
  if (cached) return cached;
  const module = await realCompileStreaming(res);
  if (url) {
    modules.set(url, module);
    send({ type: 'module', url, module });
  }
  return module;
};

let clang: Promise<{ runClang: RunClang }> | null = null;
const bundleUrl = `${CLANG_FILES}bundle.js`;
const load = () => (clang ??= import(bundleUrl).catch((err) => { clang = null; throw err; }));

const pchStandards = new Set(Object.keys(__PCH__.files));
const PCH_WAIT_MS = 3000;

type Precompiled = { bytes: Uint8Array | null; ready: Promise<Uint8Array | null>; waited: boolean };
const precompiled = new Map<string, Precompiled>();

function fetchPch(std: string): Precompiled {
  const known = precompiled.get(std);
  if (known) return known;
  const entry: Precompiled = { bytes: null, waited: false, ready: Promise.resolve(null) };
  entry.ready = unpackBytes(`${CLANG_FILES}${__PCH__.files[std]}`, { priority: 'low' })
    .then((bytes) => (entry.bytes = bytes))
    .catch(() => null);
  precompiled.set(std, entry);
  return entry;
}

function once<T>(get: () => Promise<T>): () => Promise<T> {
  let got: Promise<T> | null = null;
  return () => (got ??= get().catch((err: unknown) => {
    got = null;
    throw err;
  }));
}

const runtimeObject = once(() => unpackBytes(`${CLANG_FILES}${__PCH__.runtime}`));
const testlibHeader = once(() => unpackBytes(`${CLANG_FILES}${__HEADERS__['testlib.h']}`));
const pbds = once(pbdsHeaders);

let toolchainLoaded: Promise<unknown> | null = null;
async function pchFor(std: string | null, runClang: RunClang): Promise<Uint8Array | null> {
  if (!std) return null;
  const entry = fetchPch(std);
  await (toolchainLoaded ??= runClang(['clang++', '--version'], {}, { stdout: null, stderr: null }).catch(() => (toolchainLoaded = null)));
  if (entry.bytes || entry.waited) return entry.bytes;
  entry.waited = true;
  return Promise.race([entry.ready, new Promise<null>((resolve) => setTimeout(() => resolve(null), PCH_WAIT_MS))]);
}

self.onmessage = async (e: MessageEvent<CompilerRequest>) => {
  if (e.data.type === 'init') {
    for (const [url, module] of e.data.modules) modules.set(url, module);
    resources = e.data.resources;
    return;
  }
  const { id, source, files, name, check } = e.data;
  const t0 = performance.now();
  let dec = new TextDecoder();
  let log = '';
  const sink = (b: Uint8Array | null) => { if (b) log += dec.decode(b, { stream: true }); };
  try {
    const [{ runClang }, fastIo, ownTestlib, gcc] = await Promise.all([
      load(),
      check ? null : runtimeObject(),
      needsTestlib(source, files) ? testlibHeader() : null,
      includesPbds(source, files) ? pbds() : null,
    ]);
    send({ type: 'compiling', id });
    const args = gcc ? withGccHeaders(e.data.args) : e.data.args;
    const headers = { 'stdc++.h': STDCXX_H };
    const inputs = { ...files, bitset: __BITSET_H__, ...(ownTestlib && { 'testlib.h': ownTestlib }), ...(gcc && { [GCC_HEADERS]: gcc }), [name]: source, ...(fastIo && { [RUNTIME]: fastIo }) };
    const pch = await pchFor(pchStandard(source, args, pchStandards), runClang);
    const viaPch = pch && await runClang(withPch(args), { ...inputs, bits: { ...headers, 'stdc++.h.pch': pch } }, { stdout: sink, stderr: sink })
      .catch((err: unknown) => {
        if (!isPchError(log)) throw err;
        log = '';
        dec = new TextDecoder();
        return null;
      });
    const out = viaPch || await runClang(args, { ...inputs, bits: headers }, { stdout: sink, stderr: sink });
    if (check) {
      send({ type: 'compiled', id, ok: true, wasm: null, log, ms: Math.round(performance.now() - t0), reason: null });
      return;
    }
    const wasm = addStackCheck(out[PROGRAM]) ?? out[PROGRAM];
    send({ type: 'compiled', id, ok: true, wasm, log, ms: Math.round(performance.now() - t0), reason: null }, [wasm.buffer]);
  } catch (err) {
    const isExit = typeof (err as { code?: unknown })?.code === 'number';
    const reason = isExit ? null : String((err as Error)?.message ?? err);
    send({ type: 'compiled', id, ok: false, wasm: null, log, ms: Math.round(performance.now() - t0), reason });
  }
};
