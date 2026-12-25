import type { Files } from './files';
import { isRecord } from './json';
import type { Standard } from './problem';

export const EXPLORER_HOST = 'godbolt.org';

export interface Gcc {
  id: string;
  version: string;
}

export const GCC: Gcc = { id: 'g162', version: '16.2' };

export const CODEFORCES_GCC: Record<Standard, Gcc> = {
  'c++20': { id: 'g132', version: '13.2' },
  'c++23': { id: 'g142', version: '14.2' },
};

export const GCC_COMMANDS: Record<string, Gcc> = {
  'g++': GCC,
  'c++': GCC,
  'g++-13': CODEFORCES_GCC['c++20'],
  'g++-14': CODEFORCES_GCC['c++23'],
};

export const compileUrl = ({ id }: Gcc) => `https://${EXPLORER_HOST}/api/compiler/${id}/compile`;

export const OUTPUT_CUT = `${EXPLORER_HOST} keeps only 32 KB of a program's output, so it stopped the program there`;

export const MEMORY_CUT = `${EXPLORER_HOST} gives a program only 200 MB of memory, and most likely stopped this one for using more`;

export const KILLED = 137;

export const CORE_SLOWDOWN = 2;

export interface Build {
  gcc: Gcc;
  name: string;
  source: string;
  args: string[];
  files: Files;
}

export interface Answer {
  code: number;
  stdout: string;
  stderr: string;
  timedOut: boolean;
  truncated: boolean;
  ran: boolean;
  ms: number | null;
  build: Answer | null;
}

interface Line {
  text: string;
}

const PLAIN_ARG = /^[\w@%+=:,./-]+$/;

export const quoteArg = (arg: string) => (PLAIN_ARG.test(arg) ? arg : `'${arg.replaceAll("'", "'\\''")}'`);

const request = (build: Build, options: object) => ({
  source: build.source,
  options: { userArguments: build.args.map(quoteArg).join(' '), tools: [], libraries: [], ...options },
  lang: 'c++',
  allowStoreCodeDebug: false,
  files: Object.entries(build.files).map(([filename, contents]) => ({ filename, contents })),
});

export const compileRequest = (build: Build) => request(build, {
  compilerOptions: { skipAsm: true, executorRequest: false },
  filters: { binary: true, execute: false },
});

export const runRequest = (build: Build, stdin: string) => request(build, {
  compilerOptions: { skipAsm: true, executorRequest: true },
  filters: { execute: true },
  executeParameters: { args: [], stdin },
});

const isLines = (value: unknown): value is Line[] =>
  Array.isArray(value) && value.every((l) => isRecord(l) && typeof l.text === 'string');

const TRUNCATED = '[Truncated]';

const joinLines = (lines: Line[], name: string | null) =>
  lines.map((l) => `${name === null ? l.text : l.text.replaceAll('<source>', name)}\n`).join('');

const untruncated = (lines: Line[], truncated: boolean) => (truncated && lines.at(-1)?.text === TRUNCATED ? lines.slice(0, -1) : lines);

export function readAnswer(json: unknown, name: string): Answer | null {
  if (!isRecord(json)) return null;
  const r = json;
  const stdout = r.stdout ?? [];
  const stderr = r.stderr ?? [];
  if (typeof r.code !== 'number' || !isLines(stdout) || !isLines(stderr)) return null;
  const build = r.buildResult === undefined ? null : readAnswer(r.buildResult, name);
  if (r.buildResult !== undefined && !build) return null;
  const ran = r.didExecute === true;
  const truncated = r.truncated === true;
  const ms = Number(r.execTime);
  return {
    code: r.code,
    stdout: joinLines(untruncated(stdout, truncated), ran ? null : name),
    stderr: joinLines(untruncated(stderr, truncated), name),
    timedOut: r.timedOut === true,
    truncated,
    ran,
    ms: r.execTime !== undefined && r.execTime !== null && Number.isFinite(ms) ? Math.round(ms) : null,
    build,
  };
}

const SIGNALS: Record<number, string> = {
  4: 'Illegal instruction',
  6: 'Aborted',
  7: 'Bus error',
  8: 'Floating point exception',
  9: 'Killed',
  11: 'Segmentation fault',
};

export const signalMessage = (code: number): string | null => (code > 128 ? SIGNALS[code - 128] ?? null : null);
