import { normalizeNewlines } from './checkers';
import { clip } from './format';
import type { DiffRow, DiffWindow } from './run';

const SHOWN_CHARS = 240;

export function diffWindow(expected: string, actual: string, expLine: number | null, actLine: number | null, context = 6): DiffWindow {
  const el = normalizeNewlines(expected).split('\n'), al = normalizeNewlines(actual).split('\n');
  if (el.length && el[el.length - 1] === '') el.pop();
  if (al.length && al[al.length - 1] === '') al.pop();
  const e0 = expLine ?? actLine ?? 0, a0 = actLine ?? e0;
  const rows: DiffRow[] = [];
  for (let k = -context; k <= context; k++) {
    const ei = e0 + k, ai = a0 + k;
    if (ei < 0 && ai < 0) continue;
    const e = ei >= 0 ? el[ei] ?? null : null;
    const a = ai >= 0 ? al[ai] ?? null : null;
    if (e === null && a === null) continue;
    rows.push({
      expectedNo: e !== null ? ei + 1 : null, expected: e !== null ? clip(e, SHOWN_CHARS) : null,
      actualNo: a !== null ? ai + 1 : null, actual: a !== null ? clip(a, SHOWN_CHARS) : null,
      differs: (e ?? '').trimEnd() !== (a ?? '').trimEnd() || (e === null) !== (a === null),
      anchor: k === 0,
    });
  }
  return { rows, expectedLines: el.length, actualLines: al.length };
}
