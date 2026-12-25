import type { Files } from './files';

const WORDS = /\b(?:try|catch|throw)\b/;
const NOT_CODE = /\b\d(?:'?[\w.])*|\/\/(?:\\\r?\n|[^\n])*|\/\*[\s\S]*?(?:\*\/|$)|R"([^\s()\\]{0,16})\([\s\S]*?\)\1"|"(?:\\[\s\S]|[^"\\\n])*"|'(?:\\[\s\S]|[^'\\\n])*'/g;

export const usesExceptions = (source: string, files: Files) =>
  [source, ...Object.values(files)].some((text) => WORDS.test(text) && WORDS.test(text.replace(NOT_CODE, ' ')));

const HOLDS_AN_EXCEPTION = new Uint8Array([
  0, 0x61, 0x73, 0x6d, 1, 0, 0, 0,
  1, 4, 1, 0x60, 0, 0,
  3, 2, 1, 0,
  10, 6, 1, 4, 1, 1, 0x69, 0x0b,
]);

export const runsExceptions = () => WebAssembly.validate(HOLDS_AN_EXCEPTION);
