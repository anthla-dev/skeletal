const FEW_BYTES = 32;
const SYSTEM_CALL = 'wasi.';
const NO_PROGRAM = { memory: { buffer: new ArrayBuffer(0) } };

const encoder = new TextEncoder();
const decoder = new TextDecoder('utf-8', { ignoreBOM: true });

function bytesOf(memoryOf) {
  let bytes = new Uint8Array(0);
  return () => {
    const { buffer } = memoryOf();
    if (bytes.buffer !== buffer) bytes = new Uint8Array(buffer);
    return bytes;
  };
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

const systemCalls = (exports) => Object.fromEntries(
  Object.entries(exports).flatMap(([name, call]) => (name.startsWith(SYSTEM_CALL) ? [[name.slice(SYSTEM_CALL.length), call]] : [])),
);

export function openSystem(module, scriptOf = () => ({})) {
  let rust;
  let program = NO_PROGRAM;
  const ourBytes = bytesOf(() => rust.memory);
  const theirBytes = bytesOf(() => program.memory);
  const bytesAt = (address, length) => ourBytes().subarray(address, address + length);

  const system = {
    bytesAt,
    textAt: (address, length) => decoder.decode(bytesAt(address, length)),
    put(letter) {
      const bytes = typeof letter === 'string' ? encoder.encode(letter) : letter;
      const address = rust.reserve(bytes.length);
      bytesAt(address, bytes.length).set(bytes);
    },
    reply: (length) => bytesAt(rust.replyAddress(), length),
    get program() {
      return program;
    },
    set program(next) {
      program = next ?? NO_PROGRAM;
    },
  };

  const script = {
    failed: (message, length) => { throw new Error(`the site’s own code failed: ${system.textAt(message, length)}`); },
    readProgram: (at, into, length) => copyBytes(theirBytes(), at >>> 0, ourBytes(), into, length),
    writeProgram: (at, from, length) => copyBytes(ourBytes(), from, theirBytes(), at >>> 0, length),
    wallClockMs: () => Date.now(),
    steadyClockMs: () => performance.now(),
    sleepMs,
    fillRandom: (into, length) => void crypto.getRandomValues(bytesAt(into, length)),
    ...scriptOf(system),
  };
  rust = new WebAssembly.Instance(module, { script }).exports;
  rust.start();
  return Object.assign(system, { rust, imports: { 'wasi_snapshot_preview1': systemCalls(rust) } });
}
