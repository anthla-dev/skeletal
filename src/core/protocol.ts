import type { CheckResult } from './checkers';
import type { Files } from './files';
import type { LspMessage } from './lsp';
import type { Checker } from './problem';
import type { DiffWindow } from './run';
import type { Side } from './transcript';

type TrapKind = 'OLE' | 'STACK_OVERFLOW' | 'STACK' | 'TOO_DEEP' | 'SIGSEGV' | 'SIGFPE' | 'SIGABRT' | 'ERROR';

export interface Trap {
  kind: TrapKind;
  message: string;
}

export interface ProgramExit {
  exit: number;
  trap: Trap | null;
  wallMs: number;
  memoryBytes: number;
}

export type CompilerRequest =
  | { type: 'init'; modules: [string, WebAssembly.Module][]; resources: ArrayBuffer | null }
  | { type: 'compile'; id: number; source: string; files: Files; args: string[]; name: string; check: boolean };

export type CompilerMessage =
  | { type: 'module'; url: string; module: WebAssembly.Module }
  | { type: 'resources'; bytes: ArrayBuffer }
  | { type: 'compiling'; id: number }
  | { type: 'compiled'; id: number; ok: boolean; wasm: Uint8Array | null; log: string; ms: number; reason: string | null };

export interface RunJob {
  module: WebAssembly.Module;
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

export type ProgramJob = Omit<RunJob, 'module' | 'args' | 'stdin' | 'stdout' | 'transcript' | 'files'> & Partial<Pick<RunJob, 'args' | 'files'>>;

export type ProgramResult = { stdout: Uint8Array; stderr: Uint8Array; stdoutBytes: number; check: CheckResult | null; diff: DiffWindow | null } & ProgramExit;

export type RunnerMessage =
  | { type: 'started' }
  | { type: 'finished' }
  | ({ type: 'result' } & ProgramResult);

export type ClangdRequest =
  | { type: 'lsp'; message: LspMessage }
  | { type: 'files'; files: Files };

export type ClangdMessage =
  | { type: 'failed'; message: string }
  | { type: 'lsp'; message: LspMessage };
