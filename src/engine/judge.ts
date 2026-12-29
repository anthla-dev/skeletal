import type { Case, Code, Opinion, Outcome, Ran, Rules } from './contract';
import { engine, maybeReplyOf, put, replyOf, replyText, type Letter } from './door';

export type Run = Ran & { stdout: Uint8Array; stderr: Uint8Array };

function lettersOf(run: Run | null): Letter[] {
  if (!run) return [];
  const { exit, trap, wallMs, memoryBytes, timedOut, stuck, endedAt, error, check, stdoutBytes, stdout, stderr } = run;
  const ran: Ran = { exit, trap, wallMs, memoryBytes, timedOut, stuck, endedAt, error, check, stdoutBytes };
  return [ran, stdout, stderr];
}

export const killAfterMs = (timeLimitMs: number) => engine().killAfterMs(timeLimitMs);

export function judgeRun(rules: Rules, program: Run, helper: Run | null): Outcome | null {
  put(rules, ...lettersOf(program), ...lettersOf(helper));
  return maybeReplyOf<Outcome>(engine().judgeRun(helper !== null));
}

export const judgeTooBig = (memoryNeeded: number, memoryLimitMb: number) => replyOf<Outcome>(engine().judgeTooBig(memoryNeeded, memoryLimitMb));

export function judgeRequest(code: Code, input: string): string {
  put(code, input);
  return replyText(engine().judgeRequest());
}

export function judgeAnswer(test: Case, status: number, answer: string, checker: Run | null): Opinion {
  put(test, answer, ...lettersOf(checker));
  return replyOf<Opinion>(engine().judgeAnswer(status, checker !== null));
}
