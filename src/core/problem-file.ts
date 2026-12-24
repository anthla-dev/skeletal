import { problemUrl } from './codeforces';
import { downloadBase, isFileName, type Files } from './files';
import { formatBytes, normalizeNewlines, plural } from './format';
import { isRecord } from './json';
import { LIMITS, clamp } from './limits';
import { isChecker, isStandard, newCaseId, type Problem, type TestCase } from './problem';

const KIND = 'skeletal-problem';
const VERSION = 1;

export const PROBLEM_FILE_ENDING = '.skeletal.json';

type Opened = { problem: Problem; leftOut: string | null } | { error: string };

interface Dropped {
  cases: number;
  files: number;
  texts: number;
  settings: boolean;
}

export const problemFileName = (name: string) => `${downloadBase(name)}${PROBLEM_FILE_ENDING}`;

export const tooBigToSave = (bytes: number) => (bytes <= LIMITS.problemFileBytes
  ? null
  : `This problem takes ${formatBytes(bytes)}, and a problem file can hold ${formatBytes(LIMITS.problemFileBytes)}. Clear a large case or delete a file first.`);

export function writeProblem(p: Problem): string[] {
  const text = JSON.stringify;
  const between = (i: number) => (i ? ',\n    ' : '\n    ');
  const settings = { name: p.name, url: p.url, std: p.std, timeLimitMs: p.timeLimitMs, memoryLimitMb: p.memoryLimitMb, checker: p.checker, eps: p.eps, source: p.source };
  return [
    `{\n  "kind": ${text(KIND)},\n  "version": ${VERSION},\n`,
    ...Object.entries(settings).map(([key, value]) => `  ${text(key)}: ${text(value)},\n`),
    '  "tests": [',
    ...p.tests.flatMap(({ input, expected }, i) => [`${between(i)}{ "input": `, text(input), ', "expected": ', text(expected), ' }']),
    '\n  ],\n  "files": {',
    ...Object.entries(p.files).flatMap(([name, contents], i) => [`${between(i)}${text(name)}: `, text(contents)]),
    '\n  }\n}\n',
  ];
}

function parse(text: string): unknown {
  try {
    return JSON.parse(text.replace(/^\uFEFF/, ''));
  } catch {
    return null;
  }
}

function describe({ cases, files, texts, settings }: Dropped): string | null {
  const parts = [
    cases && plural(cases, 'case'),
    files && plural(files, 'file'),
    texts && `the end of ${plural(texts, 'text')} over the size limit`,
    settings && 'settings with values that aren’t allowed',
  ].filter((part) => typeof part === 'string');
  return parts.length ? parts.join(', ') : null;
}

export function readProblem(contents: string, fresh: Problem): Opened {
  const data = parse(contents);
  if (!isRecord(data) || data.kind !== KIND) return { error: 'It isn’t a problem saved with Download problem.' };
  if (typeof data.version !== 'number') return { error: 'It is damaged: it doesn’t say which version of Skeletal saved it.' };
  if (data.version > VERSION) return { error: 'A newer version of Skeletal saved it. Reload the page to get that version, then open the file again.' };

  const dropped: Dropped = { cases: 0, files: 0, texts: 0, settings: false };

  const setting = <T>(value: unknown, allowed: (v: unknown) => v is T, fallback: T): T => {
    if (allowed(value)) return value;
    if (value !== undefined) dropped.settings = true;
    return fallback;
  };
  const number = (value: unknown, min: number, max: number, fallback: number) => {
    const n = setting(value, (v): v is number => typeof v === 'number', fallback);
    const allowed = clamp(n, min, max);
    if (allowed !== n) dropped.settings = true;
    return allowed;
  };
  const cut = (value: string, room: number) => {
    const text = normalizeNewlines(value);
    if (text.length <= room) return text;
    dropped.texts++;
    return text.slice(0, room);
  };
  const isText = (v: unknown): v is string => typeof v === 'string';

  const tests: TestCase[] = [];
  for (const t of Array.isArray(data.tests) ? data.tests : []) {
    if (tests.length >= LIMITS.maxCases || !isRecord(t) || !isText(t.input)) dropped.cases++;
    else tests.push({ id: newCaseId(), input: cut(t.input, LIMITS.caseChars), expected: isText(t.expected) ? cut(t.expected, LIMITS.caseChars) : null });
  }

  const files: Files = {};
  let room: number = LIMITS.totalFileChars;
  for (const [name, text] of Object.entries(isRecord(data.files) ? data.files : {})) {
    if (Object.keys(files).length >= LIMITS.maxFiles || !isFileName(name) || !isText(text)) {
      dropped.files++;
      continue;
    }
    files[name] = cut(text, Math.min(LIMITS.fileChars, room));
    room -= files[name].length;
  }

  const name = cut(setting(data.name, isText, fresh.name), LIMITS.nameChars);
  const problem: Problem = {
    name,
    url: isText(data.url) ? problemUrl(data.url, name) : null,
    std: setting(data.std, isStandard, fresh.std),
    timeLimitMs: number(data.timeLimitMs, LIMITS.minTimeMs, LIMITS.maxTimeMs, fresh.timeLimitMs),
    memoryLimitMb: number(data.memoryLimitMb, LIMITS.minMemoryMb, LIMITS.maxMemoryMb, fresh.memoryLimitMb),
    checker: setting(data.checker, isChecker, fresh.checker),
    eps: number(data.eps, 0, 1, fresh.eps),
    source: cut(setting(data.source, isText, fresh.source), LIMITS.fileChars),
    tests: tests.length ? tests : fresh.tests,
    files,
  };
  return { problem, leftOut: describe(dropped) };
}
