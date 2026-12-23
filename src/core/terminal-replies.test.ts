import { describe, expect, it } from 'vitest';
import { withoutReplies } from './terminal-replies';

describe('withoutReplies', () => {
  it('drops what the terminal answers when a program asks for a colour or a setting', () => {
    expect(withoutReplies('\x1b]10;rgb:cccc/cccc/cccc\x1b\\')).toBe('');
    expect(withoutReplies('\x1b]4;1;rgb:cdcd/3131/3131\x07')).toBe('');
    expect(withoutReplies('\x1bP1$r0m\x1b\\')).toBe('');
    expect(withoutReplies('ls\x1b]11;rgb:1919/1a1a/1b1b\x1b\\ -a\r')).toBe('ls -a\r');
  });

  it('keeps what is typed: text, arrows, word keys and pasted lines', () => {
    for (const keys of ['g++ main.cpp\r', '\x1b[A', '\x1bOH', '\x1b[1;5D', '\x1bb', '\x1b[3~', '3\n1 2 3\n', '\x03', 'a]P_^X\\']) expect(withoutReplies(keys)).toBe(keys);
  });
});
