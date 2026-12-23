import { describe, expect, it } from 'vitest';
import { printable, splitKeys } from './keys';

describe('splitKeys', () => {
  it('keeps typed or pasted text together and takes control keys one at a time', () => {
    expect(splitKeys('echo a\recho b\r')).toEqual(['echo a', '\r', 'echo b', '\r']);
    expect(splitKeys('ab\x7f\x7f\t')).toEqual(['ab', '\x7f', '\x7f', '\t']);
    expect(splitKeys('')).toEqual([]);
  });

  it('keeps each escape sequence whole', () => {
    expect(splitKeys('\x1b[A\x1b[1;5D\x1b[3~x\x1bOH\x1bb')).toEqual(['\x1b[A', '\x1b[1;5D', '\x1b[3~', 'x', '\x1bOH', '\x1bb']);
    expect(splitKeys('\x1b')).toEqual(['\x1b']);
  });

  it('loses nothing, whatever arrives', () => {
    const odd = 'a\x1b[\x1b]0;t\x07\x1b[12;\r\n é😀\x1b';
    expect(splitKeys(odd).join('')).toBe(odd);
  });
});

it('tells text from control keys and escape sequences', () => {
  expect(['a', 'g++ main.cpp', 'é', ' '].every(printable)).toBe(true);
  expect(['\r', '\t', '\x03', '\x7f', '\x1b', '\x1b[A'].some(printable)).toBe(false);
});
