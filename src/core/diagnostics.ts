import type { Message } from '../engine/contract';

export interface Diagnostic extends Message {
  endLine?: number;
  endColumn?: number;
}

export const placeOf = ({ file, line }: Diagnostic) => (file ? `${file}, line ${line}` : `Line ${line}`);

export function countDiagnostics(diagnostics: readonly Diagnostic[]) {
  let errors = 0;
  let warnings = 0;
  for (const d of diagnostics) {
    if (d.severity === 'error') errors++;
    else warnings++;
  }
  return { errors, warnings };
}
