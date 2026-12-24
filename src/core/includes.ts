import { fileText, withoutDotSlash, type Files } from './files';
import type { Problem, Standard } from './problem';

export interface Code {
  source: string;
  std: Standard;
  files: Files;
}

const INCLUDE = /^[ \t]*#[ \t]*include[ \t]*"([^"\n]+)"/gm;

export function includedFiles(source: string, files: Files): Files {
  const found: Files = {};
  const queue = [source];
  while (queue.length) {
    for (const m of queue.pop()!.matchAll(INCLUDE)) {
      const name = withoutDotSlash(m[1]!);
      const text = fileText(files, name);
      if (text === undefined || Object.hasOwn(found, name)) continue;
      found[name] = text;
      queue.push(text);
    }
  }
  return found;
}

export function sameFiles(a: Files, b: Files): boolean {
  const names = Object.keys(a);
  return names.length === Object.keys(b).length && names.every((name) => a[name] === fileText(b, name));
}

const TESTLIB = /^[ \t]*#[ \t]*include[ \t]*[<"](?:\.\/)?testlib\.h[>"]/m;

export const includesTestlib = (source: string, files: Files) => [source, ...Object.values(files)].some((text) => TESTLIB.test(text));

export const needsTestlib = (source: string, files: Files) => fileText(files, 'testlib.h') === undefined && includesTestlib(source, files);

const PB_DS = /^[ \t]*#[ \t]*include[ \t]*[<"](?:ext\/pb_ds\/|bits\/extc\+\+\.h[>"])/m;

export const includesPbds = (source: string, files: Files) => [source, ...Object.values(files)].some((text) => PB_DS.test(text));

export const codeOf = ({ source, std, files }: Problem): Code => ({ source, std, files: includedFiles(source, files) });

export const sameCode = (a: Code | null, b: Code | null) =>
  !!a && !!b && a.source === b.source && a.std === b.std && sameFiles(a.files, b.files);
