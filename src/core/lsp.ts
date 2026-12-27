import { CLANGD_FOLDER } from '../engine/contract';
import type { Diagnostic } from './diagnostics';
import { SOURCE } from './files';

export const CLANGD_FILE = `${CLANGD_FOLDER}/${SOURCE}`;
export const CLANGD_URI = `file://${CLANGD_FILE}`;

interface LspPosition {
  line: number;
  character: number;
}

export interface LspRange {
  start: LspPosition;
  end: LspPosition;
}

export interface LspDiagnostic {
  range: LspRange;
  severity?: number;
  message: string;
}

export interface LspMessage {
  jsonrpc?: '2.0';
  id?: number | string | null;
  method?: string;
  params?: unknown;
  result?: unknown;
  error?: { code: number; message: string };
}

export function fromLspDiagnostics(list: readonly LspDiagnostic[]): Diagnostic[] {
  return list
    .filter((d) => d.severity === undefined || d.severity <= 2)
    .map((d) => ({
      line: d.range.start.line + 1,
      column: d.range.start.character + 1,
      endLine: d.range.end.line + 1,
      endColumn: d.range.end.character + 1,
      severity: d.severity === 2 ? 'warning' : 'error',
      message: d.message,
    }));
}
