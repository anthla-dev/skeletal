import { describe, expect, it } from 'vitest';
import { frameReader, fromLspDiagnostics, isHeader, type LspMessage } from './lsp';
import { readTar } from './tar';

const frame = (message: object) => {
  const body = new TextEncoder().encode(JSON.stringify(message));
  return [...new TextEncoder().encode(`Content-Length: ${body.length}\r\n\r\n`), ...body];
};

function tar(files: Record<string, string>) {
  const blocks: Uint8Array[] = [];
  for (const [name, text] of Object.entries(files)) {
    const head = new Uint8Array(512);
    const data = new TextEncoder().encode(text);
    head.set(new TextEncoder().encode(name), 0);
    head.set(new TextEncoder().encode(`${data.length.toString(8).padStart(11, '0')}\0`), 124);
    head[156] = 0x30;
    const body = new Uint8Array(Math.ceil(data.length / 512) * 512);
    body.set(data);
    blocks.push(head, body);
  }
  blocks.push(new Uint8Array(1024));
  const out = new Uint8Array(blocks.reduce((n, b) => n + b.length, 0));
  let at = 0;
  for (const b of blocks) {
    out.set(b, at);
    at += b.length;
  }
  return out;
}

describe('talking to clangd', () => {
  it('splits its output into messages, however the bytes arrive', () => {
    const got: LspMessage[] = [];
    const read = frameReader((m) => got.push(m));
    const first = { id: 1, result: { label: 'naïve ✓', items: Array.from({ length: 900 }, (_, i) => i) } };
    const second = { method: 'textDocument/publishDiagnostics', params: { uri: 'file:///work/main.cpp' } };
    for (const byte of [...frame(first), ...frame(second)]) read(byte);
    expect(got).toEqual([first, second]);
  });

  it('turns its errors and warnings into marks, leaving out notes and hints', () => {
    const range = (l: number, c: number, el: number, ec: number) => ({ start: { line: l, character: c }, end: { line: el, character: ec } });
    expect(fromLspDiagnostics([
      { range: range(4, 12, 4, 13), severity: 1, message: 'Expected expression' },
      { range: range(2, 8, 2, 14), severity: 2, message: "Unused variable 'unused'" },
      { range: range(0, 0, 0, 1), severity: 3, message: 'note' },
      { range: range(1, 0, 1, 1), severity: 4, message: 'hint' },
      { range: range(6, 1, 7, 2), message: 'no severity' },
    ])).toEqual([
      { line: 5, column: 13, endLine: 5, endColumn: 14, severity: 'error', message: 'Expected expression' },
      { line: 3, column: 9, endLine: 3, endColumn: 15, severity: 'warning', message: "Unused variable 'unused'" },
      { line: 7, column: 2, endLine: 8, endColumn: 3, severity: 'error', message: 'no severity' },
    ]);
  });

  it('gives it the C++, C library and compiler headers from the toolchain, and nothing else', () => {
    const files = readTar(tar({
      'include/c++/v1/vector': 'v',
      'include/wasm32-wasip1/stdio.h': 's',
      'include/stddef.h': 'd',
      'include/cuda_wrappers/new': 'x',
      'lib/wasm32-wasip1/libc.a': 'a',
    }), isHeader);
    expect(files.map(([name, data]) => [name, new TextDecoder().decode(data)])).toEqual([
      ['include/c++/v1/vector', 'v'],
      ['include/wasm32-wasip1/stdio.h', 's'],
      ['include/stddef.h', 'd'],
    ]);
  });
});
