import type { Outcome, Place, Share, Transcript } from '../engine/contract';
import { placeOf, type Diagnostic } from './diagnostics';
import type { TestCase } from './problem';
import { isAccepted, type Verdict } from './verdicts';

export interface CaseResult extends Outcome {
  id: string;
  transcript?: Transcript | null;
  crash?: Place[];
  hot?: Share[];
}

export interface CompileResult {
  ok: boolean;
  cached: boolean;
  timeMs: number;
  output: string;
  reason: string | null;
  diagnostics: Diagnostic[];
}

export interface RunSummary {
  verdict: Verdict;
  passed: number;
  total: number;
  maxTimeMs: number;
  maxMemoryKb: number;
  firstFailed: string | null;
}

export type RunEvent =
  | { type: 'compiled'; result: CompileResult }
  | { type: 'caseStarted'; id: string }
  | { type: 'caseFinished'; result: CaseResult }
  | { type: 'sampling' }
  | { type: 'sampled'; id: string; hot: Share[] }
  | { type: 'finished'; summary: RunSummary }
  | { type: 'failed'; message: string };

export type CaseState =
  | { status: 'queued' }
  | { status: 'running' }
  | { status: 'done'; result: CaseResult };

type RunPhase = 'idle' | 'compiling' | 'running' | 'sampling' | 'done';

export type RunScope = 'all' | 'failing' | { caseId: string };

export interface RunState {
  phase: RunPhase;
  caseIds: string[];
  cases: Record<string, CaseState>;
  compile: CompileResult | null;
  summary: RunSummary | null;
  error: string | null;
}

export const IDLE_RUN: RunState = { phase: 'idle', caseIds: [], cases: {}, compile: null, summary: null, error: null };

const passed = (state: CaseState | undefined) => state?.status === 'done' && isAccepted(state.result.verdict);

export function casesToRun(tests: TestCase[], cases: Record<string, CaseState>, scope: RunScope): TestCase[] {
  if (scope === 'all') return tests;
  if (scope === 'failing') {
    const failing = tests.filter((t) => !passed(cases[t.id]));
    return failing.length ? failing : tests;
  }
  return tests.filter((t) => t.id === scope.caseId);
}

export function beginRun(state: RunState, caseIds: string[]): RunState {
  const cases = { ...state.cases };
  for (const id of caseIds) cases[id] = { status: 'queued' };
  return { phase: 'compiling', caseIds, cases, compile: null, summary: null, error: null };
}

function settlePending(cases: Record<string, CaseState>, settle: (id: string) => CaseState | null): Record<string, CaseState> {
  const next = { ...cases };
  for (const [id, s] of Object.entries(next)) {
    if (s.status === 'done') continue;
    const settled = settle(id);
    if (settled) next[id] = settled;
    else delete next[id];
  }
  return next;
}

export function applyRunEvent(state: RunState, event: RunEvent): RunState {
  switch (event.type) {
    case 'compiled':
      return { ...state, compile: event.result, phase: event.result.ok ? 'running' : state.phase };
    case 'caseStarted':
      return { ...state, cases: { ...state.cases, [event.id]: { status: 'running' } } };
    case 'caseFinished':
      return { ...state, cases: { ...state.cases, [event.result.id]: { status: 'done', result: event.result } } };
    case 'sampling':
      return { ...state, phase: 'sampling' };
    case 'sampled': {
      const known = state.cases[event.id];
      if (known?.status !== 'done') return { ...state, phase: 'running' };
      return { ...state, phase: 'running', cases: { ...state.cases, [event.id]: { ...known, result: { ...known.result, hot: event.hot } } } };
    }
    case 'finished': {
      const cases = event.summary.verdict === 'CE'
        ? settlePending(state.cases, (id) => ({ status: 'done', result: { id, verdict: 'CE', reason: '' } }))
        : state.cases;
      return { ...state, cases, summary: event.summary, phase: 'done' };
    }
    case 'failed':
      return { ...state, cases: settlePending(state.cases, () => null), error: event.message, phase: 'done' };
  }
}

export function forgetCase(state: RunState, id: string): RunState {
  const cases = { ...state.cases };
  delete cases[id];
  return { ...state, cases };
}

const BUSY: readonly RunPhase[] = ['compiling', 'running', 'sampling'];

export const isBusy = (state: RunState) => BUSY.includes(state.phase);

export function runningCase(state: RunState): { number: number; total: number } {
  const finished = state.caseIds.filter((id) => state.cases[id]?.status === 'done').length;
  return { number: Math.min(finished + 1, state.caseIds.length), total: state.caseIds.length };
}

export function compileFailure(compile: CompileResult | null): string | null {
  if (!compile || compile.ok) return null;
  const firstError = compile.diagnostics.find((d) => d.severity === 'error');
  return firstError ? `${placeOf(firstError)}: ${firstError.message}` : compile.reason;
}
