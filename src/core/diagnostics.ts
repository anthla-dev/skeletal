import type { Message } from '../engine/contract';

export interface Diagnostic extends Message {
  endLine?: number;
  endColumn?: number;
}

type Line = Pick<Diagnostic, 'file' | 'line'>;

export const placeOf = ({ file, line }: Line) => (file ? `${file}, line ${line}` : `Line ${line}`);

export const lineOf = ({ file, line }: Line) => (file ? `line ${line} of ${file}` : `line ${line}`);

export function countDiagnostics(diagnostics: readonly Diagnostic[]) {
  let errors = 0;
  let warnings = 0;
  for (const d of diagnostics) {
    if (d.severity === 'error') errors++;
    else warnings++;
  }
  return { errors, warnings };
}
