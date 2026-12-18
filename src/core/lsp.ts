import type { Diagnostic } from './diagnostics';
import { SOURCE } from './files';

export const CLANGD_DIR = '/work';
export const CLANGD_FILE = `${CLANGD_DIR}/${SOURCE}`;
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

export const isHeader = (name: string) => /^include\/(c\+\+\/v1\/|wasm32-wasip1\/|[^/]+$)/.test(name);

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

export function frameReader(onMessage: (message: LspMessage) => void) {
  let buffer = new Uint8Array(4096);
  let used = 0;
  let length: number | null = null;
  const decoder = new TextDecoder();
  return (byte: number) => {
    if (used === buffer.length) {
      const grown = new Uint8Array(buffer.length * 2);
      grown.set(buffer);
      buffer = grown;
    }
    buffer[used++] = byte;
    if (length === null) {
      if (used >= 4 && buffer[used - 4] === 13 && buffer[used - 3] === 10 && buffer[used - 2] === 13 && buffer[used - 1] === 10) {
        const header = /content-length:\s*(\d+)/i.exec(decoder.decode(buffer.subarray(0, used)));
        length = header ? Number(header[1]) : 0;
        used = 0;
      }
    } else if (used === length) {
      const text = decoder.decode(buffer.subarray(0, used));
      used = 0;
      length = null;
      onMessage(JSON.parse(text) as LspMessage);
    }
  };
}
