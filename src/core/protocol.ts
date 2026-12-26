import type { Ending, Printed, Share } from '../engine/contract';
import type { ProgramSetup } from '../engine/program';
import type { Files } from './files';
import type { LspMessage } from './lsp';

export interface Program {
  linked: Uint8Array;
  wasm: Uint8Array;
}

export interface CompileOrder {
  source: string;
  files: Files;
  args: string[];
  name: string;
  check: boolean;
  needsTestlib: boolean;
  needsGccHeaders: boolean;
  precompiled: string | null;
}

export type CompilerRequest =
  | { type: 'init'; engine: WebAssembly.Module; modules: [string, WebAssembly.Module][]; resources: ArrayBuffer | null }
  | ({ type: 'compile'; id: number } & CompileOrder);

export type CompilerMessage =
  | { type: 'module'; url: string; module: WebAssembly.Module }
  | { type: 'resources'; bytes: ArrayBuffer }
  | { type: 'compiling'; id: number }
  | { type: 'compiled'; id: number; ok: boolean; program: Program | null; log: string; ms: number; reason: string | null };

export interface Sampling {
  linked: Uint8Array;
  fileNames: string[];
  fromMs: number;
  forMs: number;
}

export interface RunJob extends ProgramSetup {
  sampling?: Sampling;
  engine: WebAssembly.Module;
  module: WebAssembly.Module;
}

export type ProgramJob = Omit<ProgramSetup, 'args' | 'stdin' | 'stdout' | 'transcript' | 'files'> & Partial<Pick<ProgramSetup, 'args' | 'files'>> & { sampling?: Sampling };

export type ProgramResult = Ending & Printed & { wallMs: number; memoryBytes: number; stdout: Uint8Array; stderr: Uint8Array; stack: string; hot: Share[] };

export type RunnerMessage =
  | { type: 'started' }
  | { type: 'finished' }
  | { type: 'hot'; hot: Share[] }
  | ({ type: 'result' } & ProgramResult);

export type ClangdRequest =
  | { type: 'lsp'; message: LspMessage }
  | { type: 'files'; files: Files };

export type ClangdMessage =
  | { type: 'failed'; message: string }
  | { type: 'lsp'; message: LspMessage };
