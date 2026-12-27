import { expect, it } from 'vitest';
import { frameReader } from './frames.js';

const encoder = new TextEncoder();

function frame(message) {
  const body = encoder.encode(JSON.stringify(message));
  return [...encoder.encode(`Content-Length: ${body.length}\r\n\r\n`), ...body];
}

it('splits what clangd writes, byte by byte, into messages', () => {
  const messages = [
    { id: 1, result: { label: 'naïve ✓', items: Array.from({ length: 900 }, (_, i) => i) } },
    { method: 'textDocument/publishDiagnostics', params: { uri: 'file:///work/main.cpp' } },
  ];
  const got = [];
  const read = frameReader((text) => got.push(JSON.parse(text)));
  for (const byte of messages.flatMap(frame)) read(byte);
  expect(got).toEqual(messages);
});
