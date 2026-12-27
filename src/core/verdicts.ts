import { VERDICT_LABELS, type Verdict } from '../engine/contract';

export { VERDICT_LABELS, type Verdict };

export const verdictTone = (v: Verdict) => v.toLowerCase();

export const isAccepted = (v: Verdict) => v === 'AC' || v === 'SLOW';

export const isFailure = (v: Verdict) => !isAccepted(v) && v !== 'RAN' && v !== 'SKIP';

export function overallVerdict(verdicts: Verdict[]): Verdict {
  const failed = verdicts.find(isFailure);
  if (failed) return failed;
  if (verdicts.includes('SKIP')) return 'SKIP';
  if (verdicts.includes('RAN')) return 'RAN';
  return verdicts.includes('SLOW') ? 'SLOW' : 'AC';
}
