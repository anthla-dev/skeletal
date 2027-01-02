import { openSystem } from './system.js';

const { Exception, Suspending, promising } = WebAssembly;

const nextTurn = () => new Promise((resolve) => { setTimeout(resolve); });

const describe = (error) => JSON.stringify({
  message: String(error?.message ?? error),
  stack: String(error?.stack ?? ''),
  exception: Exception !== undefined && error instanceof Exception,
});

export function startRunner(module, send) {
  let shared = [];
  let letters = [];

  const system = openSystem(module, ({ bytesAt, textAt }) => ({
    sharedSize: (memory) => shared[memory].bytes.length,
    sharedLoad: (memory, word) => Atomics.load(shared[memory].words, word),
    sharedStore: (memory, word, value) => void Atomics.store(shared[memory].words, word, value),
    sharedAdd: (memory, word, value) => Atomics.add(shared[memory].words, word, value),
    sharedSleep: (memory, word, value) => void Atomics.wait(shared[memory].words, word, value),
    sharedWake: (memory, word) => void Atomics.notify(shared[memory].words, word),
    sharedRead: (memory, at, into, length) => bytesAt(into, length).set(shared[memory].bytes.subarray(at, at + length)),
    sharedWrite: (memory, at, from, length) => shared[memory].bytes.set(bytesAt(from, length), at),

    memoryBytes: () => system.program.memory.buffer.byteLength,
    growMemory: (pages) => {
      try {
        return system.program.memory.grow(pages) >= 0;
      } catch {
        return false;
      }
    },
    global: (name, length) => system.program[textAt(name, length)]?.value ?? 0,
    setGlobal: (name, length, value) => {
      const global = system.program[textAt(name, length)];
      if (global) global.value = value;
    },
    callWhenOutOfFuel: (table, length) => system.program[textAt(table, length)]?.set(0, rust.outOfFuel),

    putTrace: () => put(String(new Error().stack)),
    enclose: (bytes, length) => void letters.push(bytesAt(bytes, length).slice()),
    tell: (said, length) => {
      send({ text: textAt(said, length), letters }, letters.map(({ buffer }) => buffer));
      letters = [];
    },
  }));
  const { rust, imports, put, reply } = system;

  function hop(name) {
    let enter;
    return new Suspending(async (...values) => {
      rust.openStack();
      try {
        await Promise.resolve();
        enter ??= promising(system.program[name]);
        return await enter(...values);
      } finally {
        rust.closeStack();
      }
    });
  }
  const everyImport = { ...imports, deep: new Proxy({}, { get: (_, name) => hop(name) }) };

  async function makeCopy() {
    const copy = await WebAssembly.compile(reply(rust.copy()));
    send({ module: copy }, []);
    return copy;
  }

  return async function obey({ text: job, module: copy, memories, letters: files }) {
    system.program = null;
    shared = memories.map((memory) => ({ bytes: new Uint8Array(memory), words: new Int32Array(memory, 0, memory.byteLength >> 2) }));
    [...files, job].forEach((letter) => put(letter));
    rust.open();
    const program = copy ?? await makeCopy();
    let thrown = null;
    try {
      system.program = (await WebAssembly.instantiate(program, everyImport)).exports;
      if (rust.growEarly()) await nextTurn();
      rust.begin();
      const { _start } = system.program;
      await (promising ? promising(_start)() : _start());
    } catch (error) {
      thrown = error;
    }
    rust.end();
    if (thrown) put(describe(thrown));
    rust.report(thrown !== null);
  };
}
