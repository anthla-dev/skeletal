const FEW_BYTES = 32;
const SYSTEM_CALL = 'wasi.';
const NO_PROGRAM = { memory: { buffer: new ArrayBuffer(0) } };

const { Exception, Suspending, promising } = WebAssembly;
const encoder = new TextEncoder();
const decoder = new TextDecoder('utf-8', { ignoreBOM: true });

let runner;
let systemCalls;
let send;
let program = NO_PROGRAM;
let shared = [];
let enclosed = [];

function bytesOf(memoryOf) {
  let bytes = new Uint8Array(0);
  return () => {
    const { buffer } = memoryOf();
    if (bytes.buffer !== buffer) bytes = new Uint8Array(buffer);
    return bytes;
  };
}
const ourBytes = bytesOf(() => runner.memory);
const theirBytes = bytesOf(() => program.memory);

const bytesAt = (address, length) => ourBytes().subarray(address, address + length);
const textAt = (address, length) => decoder.decode(bytesAt(address, length));

function put(letter) {
  const bytes = typeof letter === 'string' ? encoder.encode(letter) : letter;
  const address = runner.reserve(bytes.length);
  bytesAt(address, bytes.length).set(bytes);
}

function copyBytes(from, first, to, at, length) {
  if (first + length > from.length || at + length > to.length) return false;
  if (length > FEW_BYTES) to.set(from.subarray(first, first + length), at);
  else for (let i = 0; i < length; i++) to[at + i] = from[first + i];
  return true;
}

function sleepMs(ms) {
  if (globalThis.SharedArrayBuffer) {
    Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms);
    return;
  }
  const until = performance.now() + ms;
  while (performance.now() < until);
}

export const script = {
  failed: (message, length) => { throw new Error(`the runner failed: ${textAt(message, length)}`); },

  sharedSize: (memory) => shared[memory].bytes.length,
  sharedLoad: (memory, word) => Atomics.load(shared[memory].words, word),
  sharedStore: (memory, word, value) => void Atomics.store(shared[memory].words, word, value),
  sharedAdd: (memory, word, value) => Atomics.add(shared[memory].words, word, value),
  sharedSleep: (memory, word, value) => void Atomics.wait(shared[memory].words, word, value),
  sharedWake: (memory, word) => void Atomics.notify(shared[memory].words, word),
  sharedRead: (memory, at, into, length) => bytesAt(into, length).set(shared[memory].bytes.subarray(at, at + length)),
  sharedWrite: (memory, at, from, length) => shared[memory].bytes.set(bytesAt(from, length), at),

  readProgram: (at, into, length) => copyBytes(theirBytes(), at >>> 0, ourBytes(), into, length),
  writeProgram: (at, from, length) => copyBytes(ourBytes(), from, theirBytes(), at >>> 0, length),
  memoryBytes: () => theirBytes().length,
  growMemory: (pages) => {
    try {
      return program.memory.grow(pages) >= 0;
    } catch {
      return false;
    }
  },
  global: (name, length) => program[textAt(name, length)]?.value ?? 0,
  setGlobal: (name, length, value) => {
    const global = program[textAt(name, length)];
    if (global) global.value = value;
  },
  callWhenOutOfFuel: (table, length) => program[textAt(table, length)]?.set(0, runner.outOfFuel),

  wallClockMs: () => Date.now(),
  steadyClockMs: () => performance.now(),
  sleepMs,
  fillRandom: (into, length) => void crypto.getRandomValues(bytesAt(into, length)),

  putTrace: () => put(String(new Error().stack)),
  enclose: (bytes, length) => void enclosed.push(bytesAt(bytes, length).slice()),
  tell: (said, length) => {
    send({ said: textAt(said, length), enclosed }, enclosed.map(({ buffer }) => buffer));
    enclosed = [];
  },
};

function hop(name) {
  let enter;
  return new Suspending(async (...values) => {
    runner.openStack();
    try {
      await Promise.resolve();
      enter ??= promising(program[name]);
      return await enter(...values);
    } finally {
      runner.closeStack();
    }
  });
}

const hops = new Proxy({}, { get: (_, name) => hop(name) });

const offered = (exports) => Object.fromEntries(
  Object.entries(exports).flatMap(([name, call]) => (name.startsWith(SYSTEM_CALL) ? [[name.slice(SYSTEM_CALL.length), call]] : [])),
);

const nextTurn = () => new Promise((resolve) => { setTimeout(resolve); });

const describe = (error) => JSON.stringify({
  message: String(error?.message ?? error),
  stack: String(error?.stack ?? ''),
  exception: Exception !== undefined && error instanceof Exception,
});

async function makeCopy() {
  const length = runner.copy();
  const module = await WebAssembly.compile(bytesAt(runner.replyAddress(), length));
  send({ module }, []);
  return module;
}

export function start(module, sendToThePage) {
  send = sendToThePage;
  runner = new WebAssembly.Instance(module, { script }).exports;
  systemCalls = offered(runner);
  runner.start();
}

export async function obey({ module, memories, letters }) {
  program = NO_PROGRAM;
  shared = memories.map((memory) => ({ bytes: new Uint8Array(memory), words: new Int32Array(memory, 0, memory.byteLength >> 2) }));
  letters.forEach((letter) => put(letter));
  runner.open();
  const copy = module ?? await makeCopy();
  let thrown = null;
  try {
    program = (await WebAssembly.instantiate(copy, { wasi_snapshot_preview1: systemCalls, deep: hops })).exports;
    if (runner.growEarly()) await nextTurn();
    runner.begin();
    await (promising ? promising(program._start)() : program._start());
  } catch (error) {
    thrown = error;
  }
  runner.end();
  if (thrown) put(describe(thrown));
  runner.report(thrown !== null);
}
