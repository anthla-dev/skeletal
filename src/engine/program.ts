import { SAMPLER, UNMAPPED, type Checker, type Ending, type Job, type Printed, type Side, type Thrown } from './contract';
import { bytesAt, engine, engineMemory, put, replyBytes, replyOf } from './door';
import { share } from './shared';

export interface ProgramSetup {
  args: string[];
  input: Uint8Array;
  stdin: SharedArrayBuffer | null;
  stdout: SharedArrayBuffer | null;
  transcript: { log: SharedArrayBuffer; side: Side } | null;
  files: Record<string, Uint8Array>;
  outputLimit: number;
  keepStdout: number;
  expected: string | null;
  checker: Checker;
  eps: number;
}

const SYSTEM_CALL = 'wasi.';
const FEW_BYTES = 32;

let attached: WebAssembly.Memory | null = null;
let unmapped = 0;
let memory = new Uint8Array(0);
let noteSample = () => {};

export function openProgram({ args, input, stdin, stdout, transcript, files, outputLimit, keepStdout, expected, checker, eps }: ProgramSetup) {
  const job: Job = {
    args,
    fileNames: Object.keys(files),
    outputLimit,
    keepStdout,
    hasExpected: expected !== null,
    checker,
    eps,
    stdin: stdin && share(stdin),
    stdout: stdout && share(stdout),
    log: transcript && [share(transcript.log), transcript.side],
  };
  attached = null;
  put(...Object.values(files), job, input, expected ?? '');
  engine().openProgram();
}

export function attach(exports: WebAssembly.Exports) {
  attached = exports.memory as WebAssembly.Memory;
  unmapped = (exports[UNMAPPED] as WebAssembly.Global | undefined)?.value ?? 0;
}

export function sampleWith(exports: WebAssembly.Exports, note: () => void) {
  noteSample = note;
  (exports[SAMPLER] as WebAssembly.Table).set(0, engine().sampleNow);
}

export const memoryBytes = () => (attached ? unmapped + attached.buffer.byteLength : 0);

export const systemCalls = (): WebAssembly.ModuleImports => Object.fromEntries(
  Object.entries(engine()).flatMap(([name, call]) => (name.startsWith(SYSTEM_CALL) ? [[name.slice(SYSTEM_CALL.length), call]] : [])),
);

export const stopTooDeep = () => engine().stopTooDeep();

export function endProgram(thrown: Thrown | null): Ending {
  if (thrown) put(thrown);
  return replyOf<Ending>(engine().endProgram(thrown !== null));
}

export const comparePrinted = () => replyOf<Printed>(engine().comparePrinted());

export const programStdout = () => replyBytes(engine().programStdout()) ?? new Uint8Array(0);

export const programStderr = () => replyBytes(engine().programStderr()) ?? new Uint8Array(0);

const placeOf = (address: number) => (address >>> 0) - unmapped;

function holds(address: number, length: number): boolean {
  if (!attached) return false;
  if (memory.buffer !== attached.buffer) memory = new Uint8Array(attached.buffer);
  const at = placeOf(address);
  return at >= 0 && at + (length >>> 0) <= memory.length;
}

function copy(from: Uint8Array, fromAddress: number, to: Uint8Array, toAddress: number, bytes: number): true {
  const [start, at, length] = [fromAddress >>> 0, toAddress >>> 0, bytes >>> 0];
  if (length <= FEW_BYTES) for (let i = 0; i < length; i++) to[at + i] = from[start + i]!;
  else to.set(from.subarray(start, start + length), at);
  return true;
}

export const programMemory = {
  readProgram: (at: number, into: number, length: number) => holds(at, length) && copy(memory, placeOf(at), engineMemory(), into, length),
  writeProgram: (at: number, from: number, length: number) => holds(at, length) && copy(engineMemory(), from, memory, placeOf(at), length),
  fillRandom: (into: number, length: number) => void bytesAt(into, length).set(crypto.getRandomValues(new Uint8Array(length))),
  wallClockMs: () => Date.now(),
  steadyClockMs: () => performance.now(),
  sleepMs: (ms: number) => void Atomics.wait(new Int32Array(new SharedArrayBuffer(4)), 0, 0, ms),
  noteSample: () => noteSample(),
};
