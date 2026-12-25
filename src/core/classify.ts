import { formatBytes } from './format';
import { LIMITS, judgedTimeMs, stackMb } from './limits';
import type { Checker } from './problem';
import type { Trap } from './protocol';
import type { Verdict } from './verdicts';

export interface ObservedRun {
  exit: number;
  trap: Trap | null;
  wallMs: number;
  memoryKb: number;
  timedOut: boolean;
  stderr: string;
  error: string | null;
}

const TERMINATED = /terminate called(?:: (.+)| after throwing an instance of '(.+)'(?:\n +what\(\): +(\S.*))?)/;

const HINTS: Partial<Record<Trap['kind'], string>> = {
  SIGSEGV: 'out-of-bounds memory access, null pointer, or overflowing a fixed-size array',
  SIGFPE: 'arithmetic error, e.g. integer division by zero',
  SIGABRT: 'aborted: failed assert, abort(), or a library check',
};

export const slowness = (wallMs: number, timeLimitMs: number, checker: Checker) => (wallMs > timeLimitMs
  ? `took ${wallMs} ms, over the time limit of ${timeLimitMs} ms; native code is usually faster${checker === 'interactive' ? '' : ', so time it with g++ -O2 in the terminal to find out'}`
  : null);

export function classify(r: ObservedRun, timeLimitMs: number, memoryLimitMb: number): { verdict: Verdict; reason: string } | null {
  const fail = (verdict: Verdict, reason: string) => ({ verdict, reason });
  if (r.error === 'cancelled') return fail('SKIP', 'cancelled');
  if (r.error) return fail('IE', r.error);
  const limit = judgedTimeMs(timeLimitMs);
  const mlKb = memoryLimitMb * 1024;
  const basis = `${timeLimitMs} ms × ${LIMITS.timeAllowance} for WebAssembly`;
  if (r.timedOut) return fail('TLE', `stopped after ${r.wallMs} ms; the limit is ${limit} ms (${basis})`);
  if (r.wallMs > limit) return fail('TLE', `wall time ${r.wallMs} ms exceeds ${limit} ms (${basis})`);
  if (r.trap?.kind === 'OLE') return fail('OLE', `output exceeded ${formatBytes(LIMITS.outputBytes)}`);
  const crashed = r.trap !== null || r.exit !== 0;
  if (r.memoryKb > mlKb) return fail('MLE', `memory ${(r.memoryKb / 1024).toFixed(1)} MB exceeds ${memoryLimitMb} MB`);
  if (crashed && r.stderr.includes('bad_alloc')) return fail('MLE', 'bad_alloc (allocation failed at the memory limit)');
  if (r.trap?.kind === 'SIGABRT' && r.memoryKb >= 0.95 * mlKb) {
    return fail('MLE', `aborted at ${(r.memoryKb / 1024).toFixed(1)} MB, within 5% of the ${memoryLimitMb} MB limit (likely an allocation failure)`);
  }
  if (r.trap?.kind === 'STACK_OVERFLOW') {
    return fail('RE', `stack overflow: the program needed more than its ${stackMb(memoryLimitMb)} MB stack; move large arrays out of recursive functions or make them global`);
  }
  if (r.trap?.kind === 'TOO_DEEP') {
    return fail('RE', 'stack overflow: the recursion went as deep as Run can follow, over a million simple calls; it may never end');
  }
  if (r.trap?.kind === 'STACK') {
    return fail('RE', 'browser stack limit: the recursion is too deep for this browser; recent versions of Chrome, Edge, Firefox and Safari go over a million calls deep');
  }
  if (r.trap?.kind === 'ERROR') return fail('RE', r.trap.message);
  if (r.trap) {
    const [, why, type, what] = TERMINATED.exec(r.stderr) ?? [];
    if (why) return fail('RE', why);
    if (type) return fail('RE', `uncaught exception of type ${type}${what ? `: ${what.slice(0, 200)}` : ''}`);
    const hint = HINTS[r.trap.kind];
    return fail('RE', `trapped with ${r.trap.kind}${hint ? ` (${hint})` : ''}`);
  }
  if (r.exit !== 0) {
    const last = r.stderr.split('\n').map((x) => x.trim()).filter(Boolean).pop() ?? '';
    return fail('RE', `exit code ${r.exit}${last ? `: ${last.slice(0, 200)}` : ''}`);
  }
  return null;
}
