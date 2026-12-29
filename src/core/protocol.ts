import type { Files } from './files';
import type { LspMessage } from './lsp';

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
  | { type: 'init'; modules: [string, WebAssembly.Module][]; resources: ArrayBuffer | null }
  | ({ type: 'compile'; id: number } & CompileOrder);

export type CompilerMessage =
  | { type: 'module'; url: string; module: WebAssembly.Module }
  | { type: 'resources'; bytes: ArrayBuffer }
  | { type: 'compiling'; id: number }
  | { type: 'compiled'; id: number; ok: boolean; linked: SharedArrayBuffer | null; log: string; ms: number; reason: string | null };

export type ClangdRequest =
  | { type: 'lsp'; message: LspMessage }
  | { type: 'files'; files: Files };

export type ClangdMessage =
  | { type: 'failed'; message: string }
  | { type: 'lsp'; message: LspMessage };
