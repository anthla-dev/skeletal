const PCH_PATH = 'bits/stdc++.h.pch';

const BITS_INCLUDE = /^#[ \t]*include[ \t]*<bits\/stdc\+\+\.h>/;
const SPLICED = /\\[ \t\r]*$/;

export function startsWithBitsInclude(source: string): boolean {
  let i = 0;
  while (i < source.length) {
    if (/\s/.test(source.charAt(i))) i++;
    else if (source.startsWith('//', i)) {
      const end = source.indexOf('\n', i);
      const stop = end < 0 ? source.length : end;
      if (SPLICED.test(source.slice(i, stop))) return false;
      i = stop;
    } else if (source.startsWith('/*', i)) {
      const end = source.indexOf('*/', i + 2);
      if (end < 0) return false;
      i = end + 2;
    } else break;
  }
  return BITS_INCLUDE.test(source.slice(i, i + 64));
}

export function pchStandard(source: string, args: string[], standards: ReadonlySet<string>): string | null {
  const std = args.find((a) => a.startsWith('-std='))?.slice('-std='.length);
  return std && standards.has(std) && startsWithBitsInclude(source) ? std : null;
}

export const withPch = (args: string[]) => [...args.slice(0, 2), '-include-pch', PCH_PATH, ...args.slice(2)];

export const isPchError = (log: string) => /precompiled (?:file|header)|PCH file|AST file/.test(log);
