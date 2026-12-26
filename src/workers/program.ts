import type { ProgramResult } from '../core/protocol';
import { ENTER, HOPS, MOST_STACKS, OVERFLOW_FLAG, type Thrown } from '../engine/contract';
import { attach, comparePrinted, endProgram, openProgram, programStderr, programStdout, stopTooDeep, systemCalls, type ProgramSetup } from '../engine/program';

type Entry = (...args: unknown[]) => Promise<unknown>;

interface StackSwitching {
  promising?: (f: WebAssembly.ExportValue | undefined) => Entry;
  Suspending?: new (f: Entry) => WebAssembly.ImportValue;
}

const { promising, Suspending } = WebAssembly as unknown as StackSwitching;

const stackOf = (err: unknown) => String((err as Error)?.stack ?? '');

function newStacks(module: WebAssembly.Module, exports: () => WebAssembly.Exports, onFull: (stack: string) => void): WebAssembly.ModuleImports {
  if (!promising || !Suspending) return {};
  let open = 0;
  const hop = (name: string) => {
    let enter: Entry | null = null;
    return new Suspending(async (...args) => {
      if (open === MOST_STACKS) {
        onFull(stackOf(new Error()));
        stopTooDeep();
      }
      open++;
      try {
        await Promise.resolve();
        enter ??= promising(exports()[`${ENTER}${name}`]);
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

const describe = (err: unknown, overflowed: boolean): Thrown =>
  ({ message: String((err as Error)?.message ?? err), overflowed, exception: isException(err) });

export async function runProgram(job: ProgramSetup & { module: WebAssembly.Module }, onStart: () => void, onEnd: () => void): Promise<ProgramResult> {
  openProgram(job);
  let instance: WebAssembly.Instance | null = null;
  let thrown: Thrown | null = null;
  let stack = '';
  let wallMs = 0;
  try {
    instance = await WebAssembly.instantiate(job.module, {
      wasi_snapshot_preview1: systemCalls(),
      [HOPS]: newStacks(job.module, () => instance!.exports, (full) => { stack = full; }),
    });
    attach(instance.exports.memory as WebAssembly.Memory);
    const main = instance.exports._start as () => void;
    onStart();
    const startedAt = performance.now();
    try {
      await (promising ? promising(main)() : main());
    } finally {
      wallMs = Math.round(performance.now() - startedAt);
    }
  } catch (err) {
    const flag = instance?.exports[OVERFLOW_FLAG] as WebAssembly.Global | undefined;
    thrown = describe(err, flag?.value === 1);
    stack ||= stackOf(err);
  }
  onEnd();
  const ending = endProgram(thrown);
  const memory = instance?.exports.memory as WebAssembly.Memory | undefined;
  return { ...ending, ...comparePrinted(), wallMs, memoryBytes: memory?.buffer.byteLength ?? 0, stdout: programStdout(), stderr: programStderr(), stack };
}
