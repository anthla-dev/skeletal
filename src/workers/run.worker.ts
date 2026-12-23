import { ConsoleStdout, File, OpenFile, PreopenDirectory, type Fd } from '@bjorn3/browser_wasi_shim';
import { check, type CheckResult } from '../core/checkers';
import { diffWindow } from '../core/diff';
import { closeReader, closeWriter } from '../core/pipe';
import type { RunJob, RunnerMessage } from '../core/protocol';
import type { DiffWindow } from '../core/run';
import { post } from './post';
import { FileStdout, OutputLimit, PipeIn, PipeOut, join, runWasm } from './wasi';

const KEEP_STDERR = 256 * 1024;

const send = (message: RunnerMessage, transfer: Transferable[] = []) => post(message, transfer);

self.onmessage = async (e: MessageEvent<RunJob>) => {
  const { module, args, input, stdin, stdout: pipe, files, outputLimit, keepStdout, expected, checker, eps } = e.data;
  const out: Uint8Array[] = [];
  const err: Uint8Array[] = [];
  let outBytes = 0;
  let stored = 0;
  let errBytes = 0;
  const keep = (b: Uint8Array) => {
    outBytes += b.length;
    if (outBytes > outputLimit) throw new OutputLimit();
    if (stored < keepStdout || expected !== null) {
      out.push(b);
      stored += b.length;
    }
  };
  const stdout = pipe ? new PipeOut(pipe, keep) : new FileStdout(keep);
  const stderr = new ConsoleStdout((b) => {
    if (errBytes < KEEP_STDERR) {
      err.push(b);
      errBytes += b.length;
    }
  });
  const fds: Fd[] = [stdin ? new PipeIn(stdin) : new OpenFile(new File(input)), stdout, stderr];
  const names = Object.entries(files);
  if (names.length) fds.push(new PreopenDirectory('.', new Map(names.map(([name, bytes]) => [name, new File(bytes, { readonly: true })]))));
  const exit = await runWasm(module, fds, () => send({ type: 'started' }), args);
  if (pipe) closeWriter(pipe);
  if (stdin) closeReader(stdin);
  send({ type: 'finished' });

  let result: CheckResult | null = null;
  let diff: DiffWindow | null = null;
  if (exit.trap === null && exit.exit === 0 && expected !== null) {
    const text = new TextDecoder().decode(join(out, stored));
    result = check(checker, expected, text, eps);
    if (!result.ok) diff = diffWindow(expected, text, result.expectedLine, result.actualLine);
  }
  const head = join(out, Math.min(stored, keepStdout));
  const stderrBytes = join(err, errBytes);
  send({ type: 'result', ...exit, stdout: head, stderr: stderrBytes, stdoutBytes: outBytes, check: result, diff }, [head.buffer, stderrBytes.buffer]);
};
