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

type Stop = (why: unknown) => never;

const TRAP = new Uint8Array([
  0, 0x61, 0x73, 0x6d, 1, 0, 0, 0,
  1, 4, 1, 0x60, 0, 0,
  3, 2, 1, 0,
  7, 8, 1, 4, 0x74, 0x72, 0x61, 0x70, 0, 0,
  10, 5, 1, 3, 0, 0, 0x0b,
]);

const trapInWasm = new WebAssembly.Instance(new WebAssembly.Module(TRAP)).exports.trap as () => never;

const stopping = (imports: WebAssembly.ModuleImports, stop: Stop) =>
  Object.fromEntries(Object.entries(imports).map(([name, call]) => [name, (...args: unknown[]) => {
    try {
      return (call as (...args: unknown[]) => unknown)(...args);
    } catch (why) {
      return stop(why);
    }
  }]));

function newStacks(module: WebAssembly.Module, exports: () => WebAssembly.Exports, stop: Stop): WebAssembly.ModuleImports {
  if (!promising || !Suspending) return {};
  let open = 0;
  const hop = (name: string) => {
    let enter: Entry | null = null;
    return new Suspending(async (...args) => {
      if (open === MAX_HOPS) stop(new TooDeep(`the recursion filled ${MAX_HOPS} stacks`));
      open++;
      try {
        await Promise.resolve();
        enter ??= promising(exports()[entryOf(name)]);
        return await enter(...args);
      } finally {
        open--;
      }
    });
  };
  const hops = WebAssembly.Module.imports(module).filter((i) => i.module === HOPS);
  return Object.fromEntries(hops.map(({ name }) => [name, hop(name)]));
}

const isException = (err: unknown) => 'Exception' in WebAssembly && err instanceof (WebAssembly.Exception as new () => object);

function trapOf(err: unknown, overflowed: boolean): Trap {
  const message = String((err as Error)?.message ?? err);
  if (err instanceof OutputLimit) return { kind: 'OLE', message };
  if (err instanceof TooDeep) return { kind: 'TOO_DEEP', message };
  if (overflowed) return { kind: 'STACK_OVERFLOW', message };
  if (/call stack|too much recursion/i.test(message)) return { kind: 'STACK', message };
  if (/out of bounds|memory access/i.test(message)) return { kind: 'SIGSEGV', message };
  if (/divi(?:de|sion) by zero|remainder by zero|integer overflow|unrepresentable/i.test(message)) return { kind: 'SIGFPE', message };
  if (/unreachable/i.test(message)) return { kind: 'SIGABRT', message };
  if (isException(err)) return { kind: 'ERROR', message: 'uncaught exception, thrown outside main' };
  return { kind: 'ERROR', message };
}

export async function runWasm(module: WebAssembly.Module, fds: Fd[], onStart: () => void, args: string[]): Promise<ProgramExit> {
  let instance: WebAssembly.Instance | null = null;
  const reasons: unknown[] = [];
  let exit = 0;
  let trap: Trap | null = null;
  let wallMs = 0;
  const stop: Stop = (why) => {
    reasons.push(why);
    return trapInWasm();
  };
  try {
    const runtime = new WASI(['main', ...args], [], fds);
    instance = await WebAssembly.instantiate(module, {
      wasi_snapshot_preview1: stopping(runtime.wasiImport as never, stop),
      [HOPS]: newStacks(module, () => instance!.exports, stop),
    });
    (runtime as unknown as { inst: WebAssembly.Instance }).inst = instance;
    const main = instance.exports._start as () => void;
    onStart();
    const startedAt = performance.now();
    try {
      await (promising ? promising(main)() : main());
    } finally {
      wallMs = Math.round(performance.now() - startedAt);
    }
  } catch (err) {
    const why = reasons.length ? reasons[0] : err;
    const flag = instance?.exports[OVERFLOW_FLAG] as WebAssembly.Global | undefined;
    if (why instanceof WASIProcExit) exit = why.code;
    else trap = trapOf(why, flag?.value === 1);
  }
  const memory = instance?.exports.memory as WebAssembly.Memory | undefined;
  return { exit, trap, wallMs, memoryBytes: memory?.buffer.byteLength ?? 0 };
}
