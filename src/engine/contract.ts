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
  "checkPauseMs": 500,
  "timeAllowance": 3,
  "graceMs": 500,
  "maxStackMb": 256
} as const;

export const REPOSITORY = "https://github.com/anthla-dev/skeletal";

export const SOURCE = "main.cpp";

export const CHECKER = "checker.cpp";

export const INTERACTOR = "interactor.cpp";

export const FIRST_INPUT = "in1";

export const TOOLS_CACHE = "skeletal-tools";

export const EXAMPLES = {
  "checker.cpp": "#include \"testlib.h\"\n\nint main(int argc, char* argv[]) {\n  registerTestlibCmd(argc, argv);\n  int n = inf.readInt();\n  int a = ouf.readInt(1, n);\n  int b = ouf.readInt(1, n);\n  if (a + b != n) quitf(_wa, \"%d + %d is not %d\", a, b, n);\n  quitf(_ok, \"%d + %d is %d\", a, b, n);\n}\n",
  "interactor.cpp": "#include <bits/stdc++.h>\nusing namespace std;\n\nint main() {\n  ifstream input(\"input.txt\");\n  int secret;\n  input >> secret;\n  for (int guess, turn = 0; turn < 20 && cin >> guess; turn++) {\n    if (guess == secret) {\n      cout << \"found\" << endl;\n      return 0;\n    }\n    cout << (guess < secret ? \"higher\" : \"lower\") << endl;\n  }\n  cerr << \"The number was not found in 20 guesses.\\n\";\n  return 1;\n}\n"
} as const;

export const EXPLORER_HOST = "godbolt.org";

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

export const CLANGD_FOLDER = "/work";

export const CLANGD_FLAGS = {
  "c++20": [
    "clang++",
    "--target=wasm32-wasip1",
    "-std=c++20",
    "-O2",
    "-Wall",
    "-Wextra",
    "-Wno-vla-cxx-extension",
    "-DONLINE_JUDGE",
    "-fwasm-exceptions",
    "-mllvm",
    "-wasm-use-legacy-eh=false",
    "-I/work",
    "-nostdinc",
    "-isystem",
    "/usr/gcc",
    "-isystem",
    "/usr/include/c++/v1",
    "-isystem",
    "/usr/include/",
    "-isystem",
    "/usr/include/wasm32-wasip1",
    "-c",
    "/work/main.cpp"
  ],
  "c++23": [
    "clang++",
    "--target=wasm32-wasip1",
    "-std=c++23",
    "-O2",
    "-Wall",
    "-Wextra",
    "-Wno-vla-cxx-extension",
    "-DONLINE_JUDGE",
    "-fwasm-exceptions",
    "-mllvm",
    "-wasm-use-legacy-eh=false",
    "-I/work",
    "-nostdinc",
    "-isystem",
    "/usr/gcc",
    "-isystem",
    "/usr/include/c++/v1",
    "-isystem",
    "/usr/include/",
    "-isystem",
    "/usr/include/wasm32-wasip1",
    "-c",
    "/work/main.cpp"
  ]
} as const;

export const CHECKERS = [
  {
    "id": "tokens",
    "label": "Tokens (whitespace ignored)"
  },
  {
    "id": "tokens_ci",
    "label": "Tokens, ignore case"
  },
  {
    "id": "float",
    "label": "Numbers with tolerance"
  },
  {
    "id": "lines",
    "label": "Lines, ignore trailing spaces"
  },
  {
    "id": "exact",
    "label": "Exact"
  },
  {
    "id": "custom",
    "label": "Any right answer, with checker.cpp"
  },
  {
    "id": "interactive",
    "label": "Interactive, with interactor.cpp"
  }
] as const;

export const VERDICT_LABELS = {
  "AC": "Accepted",
  "SLOW": "Accepted, but slow",
  "WA": "Wrong answer",
  "TLE": "Time limit exceeded",
  "ILE": "Idleness limit exceeded",
  "MLE": "Memory limit exceeded",
  "OLE": "Output limit exceeded",
  "RE": "Runtime error",
  "CE": "Compilation error",
  "RAN": "Ran without a check",
  "IE": "Judge error",
  "SKIP": "Stopped"
} as const;

export const DEFAULT_SETTINGS = {
  "timeLimitMs": 2000,
  "memoryLimitMb": 256,
  "checker": "tokens",
  "eps": 1e-6
} as const;

export const DEFAULT_COMPILE_COMMAND = "g++ -std=c++20 -O2\n-Wall -Wextra -Wshadow\n-DLOCAL -D_GLIBCXX_DEBUG\n-fsanitize=address,undefined -g\nmain.cpp -o main";

export const IMPORT_HASH = "#import=";

export const PIPE_BYTES = 65568;

export const TRANSCRIPT_BYTES = 528396;

export const TURN_BYTES = 1024;

export type Standard = "c++20" | "c++23";

export type Code = { std: Standard, source: string, files: { [key in string]: string }, };

type Program = { name: string, source: string, files: { [key in string]: string }, std: Standard, };

export type Order = { "check": Program } | { "build": { program: Program, memoryLimitMb: number, } } | { "tool": { args: Array<string>, made: string, } } | { "question": Array<string> };

export type Checker = "tokens" | "tokens_ci" | "float" | "lines" | "exact" | "custom" | "interactive";

export type Settings = { timeLimitMs: number, memoryLimitMb: number, checker: Checker, eps: number, };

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

export type Span = { to: number, file?: string, line: number, exact: boolean, };

type Sampling = { fromMs: number, forMs: number, };

export type Side = "program" | "interactor";

export type Turn = { from: Side, text: string, bytes: number, };

export type Transcript = { turns: Array<Turn>, earlier: number, };

export type Job = { args: Array<string>, fileNames: Array<string>, outputLimit: number, keepStdout: number, hasExpected: boolean, checker: Checker, eps: number, side: Side | null, sources: Array<string>, isDeep: boolean, willGoDeeper: boolean, sampling: Sampling | null, };

type Report = { wallMs: number, memoryBytes: number, crash: Array<Place>, hot: Array<Span>, exit: number, trap: Trap | null, stdoutBytes: number, check: Comparison | null, diff: DiffWindow | null, };

export type Said = { "type": "started" } | { "type": "finished" } | { "type": "sampled", hot: Array<Span>, } | { "type": "result" } & Report;

export type Facts = { includes: Array<string>, usesExceptions: boolean, usesTestlib: boolean, usesPbDs: boolean, startsWithStandardHeaders: boolean, };

type ScopeKind = "function" | "type" | "namespace";

export type Scope = { kind: ScopeKind, name: string, };

type Severity = "error" | "warning";

export type Message = { file?: string, line: number, column: number, severity: Severity, message: string, };

export type Log = { messages: Array<Message>, firstError: string | null, memoryNeeded: number | null, blamesPrecompiledHeaders: boolean, };

type Sample = { input: string, expected: string, };

export type Statement = { name: string, timeLimitMs: number | null, memoryLimitMb: number | null, checker: Checker | null, eps: number | null, ioFiles: Array<string>, samples: Array<Sample>, };
