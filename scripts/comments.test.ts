import { execFileSync } from 'node:child_process';
import { existsSync, readFileSync } from 'node:fs';
import { basename, extname } from 'node:path';
import { parseSync } from 'oxc-parser';
import { describe, expect, it } from 'vitest';

type Finder = (text: string, path: string) => number[];

const outsideStrings = (pattern: RegExp): Finder => (text) => [...text.matchAll(pattern)].filter((m) => m[1] !== undefined).map((m) => m.index);

const script: Finder = (text, path) => parseSync(path, text).comments.map((comment) => comment.start);
const slashes = outsideStrings(/"(?:\\.|[^"\\\n])*"|'(?:\\.|[^'\\\n])'|(\/\/|\/\*)/g);
const rust = outsideStrings(/(\/\/|\/\*)|r(#*)"[\s\S]*?"\2|"(?:\\[\s\S]|[^"\\])*"|'(?:\\(?:u\{[^}]*\}|x..|.)|[^'\\\n])'/gu);
const stars = outsideStrings(/"[^"\n]*"|'[^'\n]*'|(\/\*)/g);
const hashes = outsideStrings(/"[^"\n]*"|'[^'\n]*'|(?<=^|\s)(#)/gm);
const markup = outsideStrings(/(<!--)/g);
const none: Finder = () => [];

const FINDERS: Record<string, Finder> = {
  '.ts': script,
  '.tsx': script,
  '.js': script,
  '.mjs': script,
  '.cpp': slashes,
  '.h': slashes,
  '.rs': rust,
  '.json': slashes,
  '.css': stars,
  '.yml': hashes,
  '.toml': hashes,
  '.gitignore': hashes,
  '.npmrc': hashes,
  _headers: hashes,
  functional: slashes,
  type_traits: slashes,
  '.html': markup,
  '.md': markup,
  '.png': none,
  '.lock': none,
  LICENSE: none,
};

const finderFor = (path: string) => FINDERS[extname(path) || basename(path)];

const lineAt = (text: string, offset: number) => text.slice(0, offset).split('\n').length;

function comments(path: string, text: string): string[] {
  const find = finderFor(path);
  if (!find) return [`${path} is a kind of file this check does not know; add it to FINDERS`];
  return find(text, path).map((offset) => `${path}:${lineAt(text, offset)} has a comment`);
}

const tracked = execFileSync('git', ['ls-files', '--cached', '--others', '--exclude-standard'], { encoding: 'utf8' }).split('\n').filter((path) => path && existsSync(path));

describe('comments', () => {
  it('are nowhere in the repository: names, types and tests carry the meaning', () => {
    expect(tracked).toContain('scripts/comments.test.ts');
    expect(
      tracked.flatMap((path) => comments(path, readFileSync(path, 'utf8'))),
      'Skeletal has no comments. Say it with a name, a type or a test; if the code must obey it, add a check to scripts/architecture.test.ts.',
    ).toEqual([]);
  });

  it.each([
    ['a.ts', 'const a = 1;\nconst b = 2; // two'],
    ['a.d.ts', 'declare const a: string;\n/** A */'],
    ['a.js', 'const a = 1;\nconst b = 2; // two'],
    ['a.tsx', 'export const A = () => (\n  <p>{/* a */}</p>\n);'],
    ['a.cpp', 'int a = 1;\nconst char* b = "x"; /* b */'],
    ['stdc++.h', '#pragma once\n#include <map> // maps'],
    ['a.rs', "fn a<'a>(b: &'a str) -> char { '\"' }\nconst B: u8 = b'\\''; // b"],
    ['b.rs', 'const A: &str = r#"a "quoted" \\"#;\n/// A'],
    ['a.json', '{\n  "a": 1, // one\n}'],
    ['a.css', 'a { color: red; }\n/* b */'],
    ['a.yml', 'on: push\njobs: 1 # one'],
    ['a.toml', 'name = "a"\n# b'],
    ['.gitignore', 'dist\n# built'],
    ['public/_headers', '/*\n  # none'],
    ['a.html', '<p>\n<!-- a -->'],
    ['a.md', '# Title\n<!-- a -->'],
  ])('are found in %s', (path, text) => {
    expect(comments(path, text)).toEqual([`${path}:2 has a comment`]);
  });

  it.each([
    ['a.ts', 'const url = "https://godbolt.org"; const glob = "src/**/*.ts";'],
    ['a.cpp', 'const long long MOD = 1\'000\'000\'007;\nconst char* url = "https://godbolt.org";'],
    ['a.rs', 'const URL: &str = "https://a.b";\nconst RAW: &str = r##"// "# /*"##;\nconst C: [char; 3] = [\'"\', \'\\u{1b}\', \'/\'];\nfn f<\'a>() {} const D: &str = "//";'],
    ['a.json', '{ "include": ["e2e/**/*.ts", "https://a.b"] }'],
    ['a.css', 'a { background: url("data:image/svg+xml;x/*"); color: #fff; }'],
    ['a.yml', 'uses: "a # b"\nkey: a#b'],
    ['public/_headers', '/clang/*\n  Cache-Control: public'],
    ['a.md', '# Title\n\n## Part'],
  ])('are not mistaken for strings, globs, colours or headings in %s', (path, text) => {
    expect(comments(path, text)).toEqual([]);
  });

  it('say so when a new kind of file is added', () => {
    expect(comments('notes.txt', 'hello')).toEqual(['notes.txt is a kind of file this check does not know; add it to FINDERS']);
  });
});
