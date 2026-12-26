import { SOURCE } from './files';

export type TabSize = 2 | 4;

export interface EditorPrefs {
  autocomplete: boolean;
  autoClose: boolean;
  minimap: boolean;
  squiggles: boolean;
  clangd: boolean;
  fontSize: number;
  tabSize: TabSize;
  template: string | null;
  compileCommand: string | null;
}

export const TAB_SIZES: readonly TabSize[] = [2, 4];
export const DEFAULT_TAB_SIZE: TabSize = 2;
export const FONT_SIZE = { min: 10, max: 24 };

const BASE_TEMPLATE = `#include <bits/stdc++.h>

using namespace std;

int main() {
    ios::sync_with_stdio(false);
    cin.tie(nullptr);
    
    return 0;
}
`;

export const indentWith = (code: string, tabSize: TabSize) => code.replace(/^(?: {4})+/gm, (indent) => ' '.repeat((indent.length / 4) * tabSize));

export const defaultTemplate = (tabSize: TabSize) => indentWith(BASE_TEMPLATE, tabSize);

export const startingCode = (prefs: EditorPrefs) => prefs.template ?? defaultTemplate(prefs.tabSize);

export const DEFAULT_COMPILE_COMMAND = `g++ -std=c++20 -O2
-Wall -Wextra -Wshadow
-DLOCAL -D_GLIBCXX_DEBUG
-fsanitize=address,undefined -g
${SOURCE} -o main`;

const asOneLine = (text: string) => text.split(/\\?[\r\n]+/).map((line) => line.trim()).filter(Boolean).join(' ').replace(/\p{Cc}/gu, ' ');

export const compileCommand = (prefs: EditorPrefs) => asOneLine(prefs.compileCommand ?? '') || asOneLine(DEFAULT_COMPILE_COMMAND);

export function startPosition(code: string): { line: number; column: number } | null {
  const lines = code.split('\n');
  const i = lines.findIndex((l) => l.length > 0 && l.trim() === '');
  const blank = lines[i];
  return blank === undefined ? null : { line: i + 1, column: blank.length + 1 };
}

export const defaultPrefs = (fontSize: number): EditorPrefs => ({
  autocomplete: false,
  autoClose: true,
  minimap: false,
  squiggles: true,
  clangd: false,
  fontSize,
  tabSize: DEFAULT_TAB_SIZE,
  template: null,
  compileCommand: null,
});

export const samePrefs = (a: EditorPrefs, b: EditorPrefs) => (Object.keys(a) as (keyof EditorPrefs)[]).every((k) => a[k] === b[k]);
