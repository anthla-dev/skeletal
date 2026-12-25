import { SOURCE, hasFile, type Files } from './files';

export interface Diagnostic {
  file?: string;
  line: number;
  column: number;
  endLine?: number;
  endColumn?: number;
  severity: 'error' | 'warning';
  message: string;
}

const MAX_DIAGNOSTICS = 200;
const MAX_MESSAGE_CHARS = 500;
const LINE = /^(?:.*\/)?([\w.+-]+):(\d+):(?:(\d+):)?\s*(?:fatal error|error|warning)\s*:\s*(.*)$/;

export function parseDiagnostics(log: string, files: Files = {}): Diagnostic[] {
  const out: Diagnostic[] = [];
  for (const raw of log.split('\n')) {
    const m = LINE.exec(raw.trim());
    const file = m?.[1];
    if (!m || !file || (file !== SOURCE && !hasFile(files, file))) continue;
    out.push({
      ...(file === SOURCE ? {} : { file }),
      line: +m[2]!,
      column: +(m[3] ?? 1),
      severity: /warning\s*:/.test(raw) ? 'warning' : 'error',
      message: m[4]!.trim().slice(0, MAX_MESSAGE_CHARS),
    });
  }
  return out.slice(0, MAX_DIAGNOSTICS);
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
