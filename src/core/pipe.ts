const WRITTEN = 0;
const READ = 1;
const WRITER_CLOSED = 2;
const READER_CLOSED = 3;
const READER_WAITING = 4;
const WRITER_WAITING = 5;
const TO_READER = 6;
const TO_WRITER = 7;
const HEADER_BYTES = 8 * 4;

const PIPE_BYTES = 64 * 1024;

export interface PipeState {
  written: number;
  read: number;
  readerWaiting: boolean;
  writerWaiting: boolean;
}

const header = (pipe: SharedArrayBuffer) => new Int32Array(pipe, 0, HEADER_BYTES / 4);
const ring = (pipe: SharedArrayBuffer) => new Uint8Array(pipe, HEADER_BYTES);

export const createPipe = (capacity = PIPE_BYTES) => new SharedArrayBuffer(HEADER_BYTES + capacity);

function signal(h: Int32Array, index: number) {
  Atomics.add(h, index, 1);
  Atomics.notify(h, index);
}

function block(h: Int32Array, flag: number, on: number, seen: number) {
  Atomics.store(h, flag, 1);
  Atomics.wait(h, on, seen);
  Atomics.store(h, flag, 0);
}

export function pipeRead(pipe: SharedArrayBuffer, max: number): Uint8Array | null {
  const h = header(pipe);
  const data = ring(pipe);
  for (;;) {
    const seen = Atomics.load(h, TO_READER);
    const read = Atomics.load(h, READ);
    const ready = (Atomics.load(h, WRITTEN) - read) | 0;
    if (ready > 0) {
      const n = Math.min(ready, max);
      const out = new Uint8Array(n);
      const at = (read >>> 0) % data.length;
      const first = Math.min(n, data.length - at);
      out.set(data.subarray(at, at + first));
      if (first < n) out.set(data.subarray(0, n - first), first);
      Atomics.store(h, READ, (read + n) | 0);
      signal(h, TO_WRITER);
      return out;
    }
    if (Atomics.load(h, WRITER_CLOSED)) return null;
    block(h, READER_WAITING, TO_READER, seen);
  }
}

export function pipeWrite(pipe: SharedArrayBuffer, bytes: Uint8Array): boolean {
  const h = header(pipe);
  const data = ring(pipe);
  let done = 0;
  while (done < bytes.length) {
    if (Atomics.load(h, READER_CLOSED)) return false;
    const seen = Atomics.load(h, TO_WRITER);
    const written = Atomics.load(h, WRITTEN);
    const free = data.length - ((written - Atomics.load(h, READ)) | 0);
    if (free <= 0) {
      block(h, WRITER_WAITING, TO_WRITER, seen);
      continue;
    }
    const n = Math.min(free, bytes.length - done);
    const at = (written >>> 0) % data.length;
    const first = Math.min(n, data.length - at);
    data.set(bytes.subarray(done, done + first), at);
    if (first < n) data.set(bytes.subarray(done + first, done + n), 0);
    Atomics.store(h, WRITTEN, (written + n) | 0);
    signal(h, TO_READER);
    done += n;
  }
  return true;
}

export function closeWriter(pipe: SharedArrayBuffer) {
  const h = header(pipe);
  Atomics.store(h, WRITER_CLOSED, 1);
  signal(h, TO_READER);
}

export function closeReader(pipe: SharedArrayBuffer) {
  const h = header(pipe);
  Atomics.store(h, READER_CLOSED, 1);
  signal(h, TO_WRITER);
}

export function pipeState(pipe: SharedArrayBuffer): PipeState {
  const h = header(pipe);
  return {
    written: Atomics.load(h, WRITTEN),
    read: Atomics.load(h, READ),
    readerWaiting: Atomics.load(h, READER_WAITING) === 1,
    writerWaiting: Atomics.load(h, WRITER_WAITING) === 1,
  };
}

export function stuck(before: [PipeState, PipeState], after: [PipeState, PipeState]): boolean {
  const [toInteractor, toProgram] = after;
  const still = before.every((b, i) => b.written === after[i]!.written && b.read === after[i]!.read);
  const programWaits = toProgram.readerWaiting || toInteractor.writerWaiting;
  const interactorWaits = toInteractor.readerWaiting || toProgram.writerWaiting;
  return still && programWaits && interactorWaits;
}
