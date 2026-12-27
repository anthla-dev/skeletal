import { expect, it } from 'vitest';
import { unbundle } from './bundle.js';

const encoder = new TextEncoder();

it('takes a folder that came as one file apart again', () => {
  const files = { 'a.h': 'int a;\n', 'deep/"b"\n.h': '', 'é': '✓\n[' };
  const index = Object.entries(files).map(([path, text]) => [path, encoder.encode(text).length]);
  const bundle = encoder.encode(`${JSON.stringify(index)}\n${Object.values(files).join('')}`);
  expect(Object.fromEntries(unbundle(bundle).map(([path, contents]) => [path, new TextDecoder().decode(contents)]))).toEqual(files);
});
