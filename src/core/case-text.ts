import { clip, normalizeNewlines } from './format';
import { LIMITS } from './limits';

export type CaseField = 'input' | 'expected';

const CASE_TAB = /^case\/([^/]+)\/(input|expected)$/;
const PREVIEW_LINES = 8;
const PREVIEW_CHARS = 200;
const DRAWN_COLUMNS = 10_000;

export const caseTab = (id: string, field: CaseField) => `case/${id}/${field}`;

export function caseOf(tab: string): { id: string; field: CaseField } | null {
  const [, id, field] = CASE_TAB.exec(tab) ?? [];
  return id ? { id, field: field as CaseField } : null;
}

export function isLarge(text: string): boolean {
  if (text.length > LIMITS.boxChars) return true;
  let newlines = 0;
  for (let i = text.indexOf('\n'); i >= 0; i = text.indexOf('\n', i + 1)) if (++newlines > LIMITS.boxLines) return true;
  return false;
}

export function preview(text: string): { head: string[]; lines: number } {
  const head: string[] = [];
  let lines = 0;
  for (let start = 0; start < text.length; lines++) {
    const newline = text.indexOf('\n', start);
    const end = newline < 0 ? text.length : newline;
    if (lines < PREVIEW_LINES) head.push(clip(text.slice(start, end), PREVIEW_CHARS));
    start = end + 1;
  }
  return { head, lines };
}

export function hasUndrawnText(text: string): boolean {
  for (let start = 0; start + DRAWN_COLUMNS < text.length;) {
    const newline = text.lastIndexOf('\n', start + DRAWN_COLUMNS);
    if (newline < start) return true;
    start = newline + 1;
  }
  return false;
}

export function insertText(text: string, from: number, to: number, inserted: string): string {
  const before = text.slice(0, from);
  const after = text.slice(to);
  const room = Math.max(0, LIMITS.caseChars - before.length - after.length);
  return before + normalizeNewlines(inserted).slice(0, room) + after;
}
