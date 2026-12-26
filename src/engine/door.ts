type Length = number;

interface Engine {
  memory: WebAssembly.Memory;
  start: () => void;
  reserve: (length: number) => number;
  replyAddress: () => number;

  protect: () => Length;
  deepen: (stackBytes: number) => Length;
  sample: () => Length;
  locateCrash: (isDeep: boolean) => Length;
  hotLines: (isDeep: boolean) => Length;
  facts: () => Length;
  scopes: () => Length;
  readLog: () => Length;

  readStatement: () => Length;
  readLink: () => Length;

  stackMb: (memoryLimitMb: number) => number;
  maxMemoryBytes: (memoryLimitMb: number) => number;
  killAfterMs: (timeLimitMs: number) => number;

  judgeRun: (hasHelper: boolean) => Length;
  judgeTooBig: (memoryNeeded: number, memoryLimitMb: number) => Length;
  judgeRequest: () => Length;
  judgeAnswer: (status: number, hasChecker: boolean) => Length;

  openProgram: () => void;
  stopTooDeep: () => never;
  sampleNow: () => void;
  endProgram: (hasThrown: boolean) => Length;
  comparePrinted: () => Length;
  programStdout: () => Length;
  programStderr: () => Length;

  closeWriter: (pipe: number) => void;
  closeReader: (pipe: number) => void;
  watchPipes: (toInteractor: number, toProgram: number) => void;
  areStuck: (toInteractor: number) => number;
  stopWatching: (toInteractor: number) => void;
  readTranscript: (log: number) => Length;

  openShell: (host: number) => void;
  shellReceive: (host: number) => void;
  shellTypeCompileCommand: (host: number) => void;
  shellTypeTestCommand: (host: number) => void;
  shellClear: (host: number) => void;
  shellStop: (host: number) => void;
  shellNewProblem: (host: number) => void;
  shellAnswer: (host: number, question: number, status: number) => void;
}

export type Letter = string | Uint8Array | object;

const encoder = new TextEncoder();
const decoder = new TextDecoder('utf-8', { ignoreBOM: true });

let running: Engine | null = null;
let memory = new Uint8Array(0);

export function open(module: WebAssembly.Module, page: WebAssembly.ModuleImports) {
  running = new WebAssembly.Instance(module, { page }).exports as unknown as Engine;
  running.start();
}

export function engine(): Engine {
  if (!running) throw new Error('the engine has not started');
  return running;
}

export function engineMemory(): Uint8Array {
  const { buffer } = engine().memory;
  if (memory.buffer !== buffer) memory = new Uint8Array(buffer);
  return memory;
}

export function bytesAt(address: number, length: number): Uint8Array {
  const start = address >>> 0;
  return engineMemory().subarray(start, start + (length >>> 0));
}

export const textAt = (address: number, length: number) => decoder.decode(bytesAt(address, length));

function bytesOf(letter: Letter): Uint8Array {
  if (letter instanceof Uint8Array) return letter;
  return encoder.encode(typeof letter === 'string' ? letter : JSON.stringify(letter));
}

export function put(...letters: Letter[]) {
  for (const letter of letters) {
    const bytes = bytesOf(letter);
    const address = engine().reserve(bytes.length);
    bytesAt(address, bytes.length).set(bytes);
  }
}

export const replyBytes = (length: Length): Uint8Array | null => (length < 0 ? null : bytesAt(engine().replyAddress(), length).slice());

export const replyText = (length: Length) => textAt(engine().replyAddress(), length);

export const replyOf = <T>(length: Length): T => JSON.parse(replyText(length)) as T;

export const maybeReplyOf = <T>(length: Length): T | null => (length < 0 ? null : replyOf<T>(length));
