import { ConsoleStdout, Fd, WASI, WASIProcExit, wasi } from '@bjorn3/browser_wasi_shim';
import { HOPS, MAX_HOPS, entryOf } from '../core/deepen';
import { closeReader, closeWriter, pipeRead, pipeWrite } from '../core/pipe';
import type { ProgramExit, Trap } from '../core/protocol';
import { OVERFLOW_FLAG } from '../core/stackcheck';

export class OutputLimit extends Error {}

class TooDeep extends Error {}

const streamStat = (rights: number) => {
  const fdstat = new wasi.Fdstat(wasi.FILETYPE_REGULAR_FILE, 0);
  fdstat.fs_rights_base = BigInt(rights);
  return { ret: 0, fdstat };
};

export class FileStdout extends ConsoleStdout {
  fd_fdstat_get() {
    return streamStat(wasi.RIGHTS_FD_WRITE);
  }
}

export class PipeIn extends Fd {
  constructor(private readonly pipe: SharedArrayBuffer) {
    super();
  }

  fd_fdstat_get() {
    return streamStat(wasi.RIGHTS_FD_READ);
  }

  fd_read(size: number) {
    return { ret: 0, data: pipeRead(this.pipe, size) ?? new Uint8Array(0) };
  }

  fd_close() {
    closeReader(this.pipe);
    return 0;
  }
}

export class PipeOut extends Fd {
  constructor(private readonly pipe: SharedArrayBuffer, private readonly copy: (bytes: Uint8Array) => void) {
    super();
  }

  fd_fdstat_get() {
    return streamStat(wasi.RIGHTS_FD_WRITE);
  }

  fd_write(data: Uint8Array) {
    this.copy(data);
    if (!pipeWrite(this.pipe, data)) return { ret: wasi.ERRNO_PIPE, nwritten: 0 };
    return { ret: 0, nwritten: data.length };
  }

  fd_close() {
    closeWriter(this.pipe);
    return 0;
  }
}

export function join(chunks: Uint8Array[], total: number): Uint8Array {
  const out = new Uint8Array(total);
  let o = 0;
  for (const c of chunks) {
    if (o >= total) break;
    const part = c.length <= total - o ? c : c.subarray(0, total - o);
    out.set(part, o);
    o += part.length;
  }
  return out;
}

type Entry = (...args: unknown[]) => Promise<unknown>;

interface StackSwitching {
  promising?: (f: WebAssembly.ExportValue | undefined) => Entry;
  Suspending?: new (f: Entry) => WebAssembly.ImportValue;
}

const { promising, Suspending } = WebAssembly as unknown as StackSwitching;

function newStacks(module: WebAssembly.Module, exports: () => WebAssembly.Exports): WebAssembly.ModuleImports {
  if (!promising || !Suspending) return {};
  let open = 0;
  const hop = (name: string) => {
    let enter: Entry | null = null;
    return new Suspending(async (...args) => {
      if (open === MAX_HOPS) throw new TooDeep(`the recursion filled ${MAX_HOPS} stacks`);
      open++;
      await Promise.resolve();
      enter ??= promising(exports()[entryOf(name)]);
      const result = await enter(...args);
      open--;
      return result;
    });
  };
  const hops = WebAssembly.Module.imports(module).filter((i) => i.module === HOPS);
  return Object.fromEntries(hops.map(({ name }) => [name, hop(name)]));
}

async function start(runtime: WASI, instance: WebAssembly.Instance): Promise<number> {
  if (!promising) return runtime.start(instance as never);
  (runtime as unknown as { inst: WebAssembly.Instance }).inst = instance;
  try {
    await promising(instance.exports._start)();
    return 0;
  } catch (e) {
    if (e instanceof WASIProcExit) return e.code;
    throw e;
  }
}

function trapOf(err: unknown, overflowed: boolean): Trap {
  const message = String((err as Error)?.message ?? err);
  if (err instanceof OutputLimit) return { kind: 'OLE', message };
  if (err instanceof TooDeep) return { kind: 'TOO_DEEP', message };
  if (overflowed) return { kind: 'STACK_OVERFLOW', message };
  if (/call stack|too much recursion/i.test(message)) return { kind: 'STACK', message };
  if (/out of bounds|memory access/i.test(message)) return { kind: 'SIGSEGV', message };
  if (/divi(?:de|sion) by zero|remainder by zero|integer overflow|unrepresentable/i.test(message)) return { kind: 'SIGFPE', message };
  if (/unreachable/i.test(message)) return { kind: 'SIGABRT', message };
  return { kind: 'ERROR', message };
}

export async function runWasm(module: WebAssembly.Module, fds: Fd[], onStart: () => void, args: string[]): Promise<ProgramExit> {
  let instance: WebAssembly.Instance | null = null;
  let exit = 0;
  let trap: Trap | null = null;
  let wallMs = 0;
  try {
    const runtime = new WASI(['main', ...args], [], fds);
    instance = await WebAssembly.instantiate(module, { wasi_snapshot_preview1: runtime.wasiImport as never, [HOPS]: newStacks(module, () => instance!.exports) });
    onStart();
    const startedAt = performance.now();
    try {
      exit = await start(runtime, instance);
    } finally {
      wallMs = Math.round(performance.now() - startedAt);
    }
  } catch (err) {
    const flag = instance?.exports[OVERFLOW_FLAG] as WebAssembly.Global | undefined;
    trap = trapOf(err, flag?.value === 1);
  }
  const memory = instance?.exports.memory as WebAssembly.Memory | undefined;
  return { exit, trap, wallMs, memoryBytes: memory?.buffer.byteLength ?? 0 };
}
