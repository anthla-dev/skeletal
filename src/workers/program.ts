import { ConsoleStdout, File, OpenFile, PreopenDirectory, type Fd } from '@bjorn3/browser_wasi_shim';
import { check, type CheckResult } from '../core/checkers';
import { diffWindow } from '../core/diff';
import { lastBytes } from '../core/last-bytes';
import { closeReader, closeWriter } from '../core/pipe';
import type { ProgramResult, RunJob } from '../core/protocol';
import type { DiffWindow } from '../core/run';
import { transcriptWriter } from '../core/transcript';
import { FileStdout, OutputLimit, PipeIn, PipeOut, join, runWasm } from './wasi';

const KEEP_STDERR = 256 * 1024;

export async function runProgram(job: RunJob, onStart: () => void, onEnd: () => void): Promise<ProgramResult> {
  const { module, args, input, stdin, stdout: pipe, transcript, files, outputLimit, keepStdout, expected, checker, eps } = job;
  const out: Uint8Array[] = [];
  const errors = lastBytes(KEEP_STDERR);
  let outBytes = 0;
  let stored = 0;
  const keep = (b: Uint8Array) => {
    outBytes += b.length;
    if (outBytes > outputLimit) throw new OutputLimit();
    if (stored < keepStdout || expected !== null) {
      out.push(b);
      stored += b.length;
    }
  };
  const note = transcript && transcriptWriter(transcript.log, transcript.side);
  const stdout = pipe ? new PipeOut(pipe, (b) => { keep(b); note?.(b); }) : new FileStdout(keep);
  const stderr = new ConsoleStdout(errors.push);
  const fds: Fd[] = [stdin ? new PipeIn(stdin) : new OpenFile(new File(input)), stdout, stderr];
  const names = Object.entries(files);
  if (names.length) fds.push(new PreopenDirectory('.', new Map(names.map(([name, bytes]) => [name, new File(bytes)]))));
  const exit = await runWasm(module, fds, onStart, args);
  if (pipe) closeWriter(pipe);
  if (stdin) closeReader(stdin);
  onEnd();

  let result: CheckResult | null = null;
  let diff: DiffWindow | null = null;
  if (exit.trap === null && exit.exit === 0 && expected !== null) {
    const text = new TextDecoder().decode(join(out, stored));
    result = check(checker, expected, text, eps);
    if (!result.ok) diff = diffWindow(expected, text, result.expectedLine, result.actualLine);
  }
  return { ...exit, stdout: join(out, Math.min(stored, keepStdout)), stderr: errors.read(), stdoutBytes: outBytes, check: result, diff };
}
