import { PIPE_BYTES, TRANSCRIPT_BYTES, type Transcript } from './contract';
import { bytesAt, engine, replyOf } from './door';

interface SharedMemory {
  bytes: Uint8Array;
  words: Int32Array;
}

const memories = new Map<number, SharedMemory>();
let nextMemory = 1;

export const createPipe = () => new SharedArrayBuffer(PIPE_BYTES);

export const createTranscript = () => new SharedArrayBuffer(TRANSCRIPT_BYTES);

export function share(memory: SharedArrayBuffer): number {
  memories.set(nextMemory, { bytes: new Uint8Array(memory), words: new Int32Array(memory) });
  return nextMemory++;
}

function sharing<T>(memory: SharedArrayBuffer, act: (id: number) => T): T {
  const id = share(memory);
  try {
    return act(id);
  } finally {
    memories.delete(id);
  }
}

export const closeWriter = (pipe: SharedArrayBuffer) => sharing(pipe, (id) => engine().closeWriter(id));

export const closeReader = (pipe: SharedArrayBuffer) => sharing(pipe, (id) => engine().closeReader(id));

export const readTranscript = (log: SharedArrayBuffer) => sharing(log, (id) => replyOf<Transcript>(engine().readTranscript(id)));

export function watchPipes(toInteractor: SharedArrayBuffer, toProgram: SharedArrayBuffer) {
  const [there, back] = [share(toInteractor), share(toProgram)];
  engine().watchPipes(there, back);
  return {
    areStuck: () => engine().areStuck(there) !== 0,
    stop: () => {
      engine().stopWatching(there);
      memories.delete(there);
      memories.delete(back);
    },
  };
}

const wordsOf = (id: number) => memories.get(id)!.words;
const bytesOf = (id: number) => memories.get(id)!.bytes;

export const sharedMemory = {
  sharedSize: (id: number) => bytesOf(id).length,
  sharedLoad: (id: number, word: number) => Atomics.load(wordsOf(id), word),
  sharedStore: (id: number, word: number, value: number) => void Atomics.store(wordsOf(id), word, value),
  sharedAdd: (id: number, word: number, value: number) => Atomics.add(wordsOf(id), word, value),
  sharedSleep: (id: number, word: number, value: number) => void Atomics.wait(wordsOf(id), word, value),
  sharedWake: (id: number, word: number) => void Atomics.notify(wordsOf(id), word),
  sharedRead: (id: number, at: number, into: number, length: number) => bytesAt(into, length).set(bytesOf(id).subarray(at, at + length)),
  sharedWrite: (id: number, at: number, from: number, length: number) => bytesOf(id).set(bytesAt(from, length), at),
};
