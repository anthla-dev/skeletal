export const LIMITS = {
  "minTimeMs": 100,
  "maxTimeMs": 10000,
  "minMemoryMb": 16,
  "maxMemoryMb": 1024,
  "maxCases": 20,
  "caseChars": 8388608,
  "boxChars": 65536,
  "boxLines": 2000,
  "maxFiles": 50,
  "fileChars": 4194304,
  "totalFileChars": 33554432,
  "nameChars": 200,
  "downloadNameChars": 100,
  "problemFileBytes": 268435456,
  "templateChars": 65536,
  "commandChars": 16384,
  "outputBytes": 67108864,
  "shownStdoutChars": 65536,
  "shownStderrChars": 16384,
  "terminalChars": 2097152,
  "runBudgetMs": 120000,
  "timeAllowance": 3,
  "graceMs": 500,
  "maxStackMb": 256
} as const;

export const SOURCE = "main.cpp";

export const FIRST_INPUT = "in1";

export const TOOLS_CACHE = "skeletal-tools";

export const EXPLORER_HOST = "godbolt.org";

export const CORE_SLOWDOWN = 2;

export const GCC = {
  "id": "g162",
  "version": "16.2"
} as const;

export const CODEFORCES_GCC = {
  "c++20": {
    "id": "g132",
    "version": "13.2"
  },
  "c++23": {
    "id": "g142",
    "version": "14.2"
  }
} as const;

export const IMPORT_HASH = "#import=";

export const OVERFLOW_FLAG = "__skeletal_stack_overflow";

export const UNMAPPED = "__skeletal_unmapped";

export const SAMPLER = "__skeletal_sampler";

export const FUEL = "__skeletal_fuel";

export const HOPS = "deep";

export const ENTER = "enter ";

export const MOST_STACKS = 1024;

export const STACK_BYTES = 500000;

export const PIPE_BYTES = 65568;

export const TRANSCRIPT_BYTES = 528396;

export const TURN_BYTES = 1024;

export type Standard = "c++20" | "c++23";

export type Code = { std: Standard, source: string, files: { [key in string]: string }, };

export type Checker = "tokens" | "tokens_ci" | "float" | "lines" | "exact" | "custom" | "interactive";

type Comparison = { ok: boolean, message: string, expectedLine: number | null, actualLine: number | null, };

type DiffRow = { expectedNo: number | null, expected: string | null, actualNo: number | null, actual: string | null, differs: boolean, anchor: boolean, };

export type DiffWindow = { rows: Array<DiffRow>, expectedLines: number, actualLines: number, };

export type Verdict = "AC" | "SLOW" | "WA" | "TLE" | "ILE" | "MLE" | "OLE" | "RE" | "CE" | "RAN" | "IE" | "SKIP";

type TrapKind = "OLE" | "STACK_OVERFLOW" | "STACK" | "TOO_DEEP" | "SIGSEGV" | "SIGFPE" | "SIGABRT" | "ERROR";

type Trap = { kind: TrapKind, message: string, };

export type Rules = { timeLimitMs: number, memoryLimitMb: number, checker: Checker, hasExpected: boolean, };

export type Ran = { exit: number, trap: Trap | null, wallMs: number, memoryBytes: number, timedOut: boolean, stuck: boolean, endedAt: number, error: string | null, check: Comparison | null, stdoutBytes: number, };

export type Outcome = { verdict: Verdict, reason: string, checkMessage?: string | null, timeMs?: number, memoryKb?: number, stdout?: string, stdoutBytes?: number, stdoutTruncated?: boolean, stderr?: string, stderrTruncated?: boolean, diff?: DiffWindow | null, };

export type Case = { timeLimitMs: number, checker: Checker, eps: number, expected: string | null, };

export type Opinion = { "outcome": Outcome } | { "toCheck": string };

export type Place = { file?: string, line: number, exact: boolean, };

export type Moment = { ms: number, stack: string, };

export type Span = { to: number, file?: string, line: number, exact: boolean, };

export type Side = "program" | "interactor";

export type Turn = { from: Side, text: string, bytes: number, };

export type Transcript = { turns: Array<Turn>, earlier: number, };

export type Job = { args: Array<string>, fileNames: Array<string>, outputLimit: number, keepStdout: number, hasExpected: boolean, checker: Checker, eps: number, stdin: number | null, stdout: number | null, log: [number, Side] | null, };

export type Thrown = { message: string, overflowed: boolean, exception: boolean, };

export type Ending = { exit: number, trap: Trap | null, };

export type Printed = { stdoutBytes: number, check: Comparison | null, diff: DiffWindow | null, };

export type Facts = { includes: Array<string>, usesExceptions: boolean, usesTestlib: boolean, usesPbDs: boolean, startsWithStandardHeaders: boolean, };

type ScopeKind = "function" | "type" | "namespace";

export type Scope = { kind: ScopeKind, name: string, };

type Severity = "error" | "warning";

export type Message = { file?: string, line: number, column: number, severity: Severity, message: string, };

export type Log = { messages: Array<Message>, firstError: string | null, memoryNeeded: number | null, blamesPrecompiledHeaders: boolean, };

type Sample = { input: string, expected: string, };

export type Statement = { name: string, timeLimitMs: number | null, memoryLimitMb: number | null, checker: Checker | null, eps: number | null, ioFiles: Array<string>, samples: Array<Sample>, };
