import { factsOf } from '../engine/code';
import type { Code } from '../engine/contract';
import { fileText, type Files } from './files';
import type { Problem } from './problem';

export type { Code };

interface CodeFacts {
  files: Files;
  usesExceptions: boolean;
  usesTestlib: boolean;
  usesPbDs: boolean;
  startsWithStandardHeaders: boolean;
}

export function readCode(source: string, files: Files): CodeFacts {
  const found: Files = {};
  const first = factsOf(source);
  const all = [first];
  for (const { includes } of all) {
    for (const name of includes) {
      const text = fileText(files, name);
      if (text === undefined || Object.hasOwn(found, name)) continue;
      found[name] = text;
      all.push(factsOf(text));
    }
  }
  return {
    files: found,
    usesExceptions: all.some((facts) => facts.usesExceptions),
    usesTestlib: all.some((facts) => facts.usesTestlib),
    usesPbDs: all.some((facts) => facts.usesPbDs),
    startsWithStandardHeaders: first.startsWithStandardHeaders,
  };
}

export function sameFiles(a: Files, b: Files): boolean {
  const names = Object.keys(a);
  return names.length === Object.keys(b).length && names.every((name) => a[name] === fileText(b, name));
}

export const codeOf = ({ source, std, files }: Problem): Code => ({ source, std, files: readCode(source, files).files });

export const sameCode = (a: Code | null, b: Code | null) =>
  !!a && !!b && a.source === b.source && a.std === b.std && sameFiles(a.files, b.files);
