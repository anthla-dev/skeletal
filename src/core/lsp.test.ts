import { expect, it } from 'vitest';
import { fromLspDiagnostics } from './lsp';

it('turns the errors and warnings of clangd into marks, leaving out notes and hints', () => {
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
