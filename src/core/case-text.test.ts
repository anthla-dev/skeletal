import { describe, expect, it } from 'vitest';
import { caseOf, caseTab, hasUndrawnText, insertText, isLarge, preview } from './case-text';
import { isFileName } from './files';
import { LIMITS } from './limits';

const lines = (n: number) => '7\n'.repeat(n);

describe('large case texts', () => {
  it('counts a text as large by its lines or by its size', () => {
    expect([isLarge(''), isLarge(lines(LIMITS.boxLines)), isLarge(lines(LIMITS.boxLines + 1))]).toEqual([false, false, true]);
    expect([isLarge('x'.repeat(LIMITS.boxChars)), isLarge('x'.repeat(LIMITS.boxChars + 1))]).toEqual([false, true]);
  });

  it('shows the first lines and counts them all, with or without a newline at the end', () => {
    expect(preview('')).toEqual({ head: [], lines: 0 });
    expect(preview('3\n1 2 3\n')).toEqual({ head: ['3', '1 2 3'], lines: 2 });
    expect(preview('3\n1 2 3')).toEqual({ head: ['3', '1 2 3'], lines: 2 });
    expect(preview('\n\n')).toEqual({ head: ['', ''], lines: 2 });
    const { head, lines: count } = preview(lines(5000));
    expect([head.length, count]).toEqual([8, 5000]);
  });

  it('cuts long lines short in the preview', () => {
    const { head, lines: count } = preview(`2\n${'5 '.repeat(100_000)}\n`);
    expect(count).toBe(2);
    expect(head[1]).toHaveLength(200);
    expect(head[1]).toMatch(/^5 5 .*…$/);
  });

  it('puts a paste where the selection was, with plain newlines', () => {
    expect(insertText('a\nb\nc', 2, 3, '1\r\n2\r3')).toBe('a\n1\n2\n3\nc');
    expect(insertText('', 0, 0, '5\r\n')).toBe('5\n');
    expect(insertText('abc', 0, 3, '')).toBe('');
  });

  it('cuts a paste that does not fit, and keeps the text on both sides of it', () => {
    const text = insertText('ab', 1, 1, 'x'.repeat(LIMITS.caseChars));
    expect(text).toHaveLength(LIMITS.caseChars);
    expect([text[0], text[1], text.at(-2), text.at(-1)]).toEqual(['a', 'x', 'x', 'b']);
    const full = 'y'.repeat(LIMITS.caseChars);
    expect(insertText(full, 5, 5, 'more')).toBe(full);
  });

  it('finds lines too long for the editor to draw', () => {
    const long = '1'.repeat(10_001);
    expect([hasUndrawnText(''), hasUndrawnText('1'.repeat(10_000)), hasUndrawnText(long)]).toEqual([false, false, true]);
    expect([hasUndrawnText(`2\n${long}`), hasUndrawnText(`${long}\n2\n`), hasUndrawnText(`${lines(9000)}${long}\n${lines(9000)}`)]).toEqual([true, true, true]);
    expect([hasUndrawnText(lines(100_000)), hasUndrawnText(`${'1'.repeat(10_000)}\n`.repeat(50))]).toEqual([false, false]);
  });

  it('names tabs in a way that no file can be named', () => {
    const tab = caseTab('k3x9', 'expected');
    expect(caseOf(tab)).toEqual({ id: 'k3x9', field: 'expected' });
    expect(isFileName(tab)).toBe(false);
    expect(['main.cpp', 'in1', 'case', 'case/x', 'case/x/output', 'case/x/input/y'].map(caseOf)).toEqual([null, null, null, null, null, null]);
  });
});
