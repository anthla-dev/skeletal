import { INTERACTOR, hasFile } from './files';
import { normalizeNewlines } from './format';
import { LIMITS, clamp } from './limits';
import { newCaseId, type Checker, type Problem } from './problem';

interface Sample {
  input: string;
  expected: string;
}

export interface Statement {
  name: string;
  url: string | null;
  timeLimitMs: number | null;
  memoryLimitMb: number | null;
  checker: Checker | null;
  eps: number | null;
  ioFiles: string[];
  samples: Sample[];
}

const TIME = /(?:time limit per test|ограничение по времени на тест)[\s:]*(\d+(?:[.,]\d+)?)\s*(ms|milli|мс|милли)?/i;
const MEMORY = /(?:memory limit per test|ограничение по памяти на тест)[\s:]*(\d+(?:[.,]\d+)?)\s*([kgкг])?/i;
const IO_FILES = [/(?:input|ввод)\s*([\w-]+\.\w+)/i, /(?:output|вывод)\s*([\w-]+\.\w+)/i];
const HEADER_REST = 200;

const INTERACTION = /^(?:interaction|протокол взаимодействия)$/i;
const ANY_LETTER_CASE = /(?:print|output|write)[^.\n]{0,100}in any (?:letter )?case(?!\w)|в любом регистре/i;
const TOLERANCE = /(?:error|погрешност)[^.]{0,150}?(?:10\s*\^?\s*\{?\s*[-−–]\s*|1e-)(\d{1,2})/i;

const EXAMPLES = /^(?:examples?|примеры?)$/i;
const INPUT = /^(?:input|входные данные)\s*(?:copy|скопировать)?$/i;
const OUTPUT = /^(?:output|выходные данные)\s*(?:copy|скопировать)?$/i;
const COPY = /^(?:copy|скопировать)$/i;
const END = /^(?:note|примечание)$|^codeforces (?:\(c\)|©)/i;

const plain = (text: string) => normalizeNewlines(text).replace(/[\u200B\uFEFF]/g, '').replace(/[\u00A0\u2000-\u200A\u202F]/g, ' ');

const number = (text: string) => Number(text.replace(',', '.'));

export const cleanSample = (text: string) => plain(text).replace(/^(?:[ \t]*\n)+/, '').replace(/\s+$/, '');

function findExamples(lines: string[]): number {
  let last = -1;
  lines.forEach((line, i) => {
    if (EXAMPLES.test(line) && INPUT.test(lines.slice(i + 1).find(Boolean) ?? '')) last = i;
  });
  return last;
}

function readSamples(lines: string[]): Sample[] {
  const words = lines.map((line) => line.trim());
  const start = findExamples(words);
  if (start < 0) return [];
  const samples: { input: string[]; expected: string[] }[] = [];
  let into: string[] | null = null;
  for (let i = start + 1; i < lines.length; i++) {
    const word = words[i]!;
    if (END.test(word)) break;
    if (INPUT.test(word)) {
      samples.push({ input: [], expected: [] });
      into = samples.at(-1)!.input;
    } else if (OUTPUT.test(word)) into = samples.at(-1)?.expected ?? null;
    else if (into && !(COPY.test(word) && !into.some(Boolean))) into.push(lines[i]!);
  }
  return samples.map(({ input, expected }) => ({ input: cleanSample(input.join('\n')), expected: cleanSample(expected.join('\n')) }));
}

export function readStatement(copied: string): Statement | null {
  const text = plain(copied);
  const lines = text.split('\n');
  const time = TIME.exec(text);
  const memory = MEMORY.exec(text);
  const samples = readSamples(lines);
  if (!time && !samples.length) return null;
  const tolerance = TOLERANCE.exec(text);
  const checker = lines.some((line) => INTERACTION.test(line.trim())) ? 'interactive' : tolerance ? 'float' : ANY_LETTER_CASE.test(text) ? 'tokens_ci' : null;
  const header = memory ? text.slice(memory.index, memory.index + HEADER_REST) : '';
  return {
    name: time ? text.slice(0, time.index).split('\n').map((line) => line.trim()).filter(Boolean).at(-1) ?? '' : '',
    url: null,
    timeLimitMs: time ? Math.round(number(time[1]!) * (time[2] ? 1 : 1000)) : null,
    memoryLimitMb: memory ? Math.round(number(memory[1]!) * ({ k: 1 / 1024, к: 1 / 1024, g: 1024, г: 1024 }[memory[2]?.toLowerCase() ?? ''] ?? 1)) : null,
    checker,
    eps: checker === 'float' && tolerance ? Number(`1e-${tolerance[1]}`) : null,
    ioFiles: IO_FILES.flatMap((pattern) => pattern.exec(header)?.[1] ?? []),
    samples,
  };
}

const seconds = (ms: number) => `${ms / 1000} s`;

export function toProblem(statement: Statement, base: Problem): { problem: Problem; notes: string[] } {
  const { name, url, checker, eps, ioFiles, samples } = statement;
  const timeLimitMs = clamp(statement.timeLimitMs ?? base.timeLimitMs, LIMITS.minTimeMs, LIMITS.maxTimeMs);
  const memoryLimitMb = clamp(statement.memoryLimitMb ?? base.memoryLimitMb, LIMITS.minMemoryMb, LIMITS.maxMemoryMb);
  const kept = samples.slice(0, LIMITS.maxCases);
  const cut = (text: string) => text.slice(0, LIMITS.caseChars);
  const isCut = kept.some(({ input, expected }) => input.length > LIMITS.caseChars || expected.length > LIMITS.caseChars);
  const notes = [
    statement.timeLimitMs !== null && statement.timeLimitMs !== timeLimitMs && `The time limit is ${seconds(statement.timeLimitMs)} there and ${seconds(timeLimitMs)} here, because Skeletal allows ${seconds(LIMITS.minTimeMs)} to ${seconds(LIMITS.maxTimeMs)}.`,
    statement.memoryLimitMb !== null && statement.memoryLimitMb !== memoryLimitMb && `The memory limit is ${statement.memoryLimitMb} MB there and ${memoryLimitMb} MB here, because Skeletal allows ${LIMITS.minMemoryMb} to ${LIMITS.maxMemoryMb} MB.`,
    ioFiles.length > 0 && `There, programs use ${ioFiles.join(' and ')}. Here they read standard input and write standard output.`,
    checker === 'interactive' && !hasFile(base.files, INTERACTOR) && `It is interactive, so Run needs your own ${INTERACTOR}. Settings can make one to start from, below Compare output.`,
    !samples.length && 'It has no samples, so there is one empty case.',
    samples.length > kept.length && `Only the first ${kept.length} of its ${samples.length} samples fit.`,
    isCut && 'A sample was too long, so its end is missing.',
  ].filter((note) => typeof note === 'string');
  const problem: Problem = {
    ...base,
    name: name.slice(0, LIMITS.nameChars),
    url,
    timeLimitMs,
    memoryLimitMb,
    ...(checker && { checker }),
    ...(eps && { eps }),
    tests: kept.length ? kept.map(({ input, expected }) => ({ id: newCaseId(), input: cut(input), expected: cut(expected) })) : base.tests,
  };
  return { problem, notes };
}
