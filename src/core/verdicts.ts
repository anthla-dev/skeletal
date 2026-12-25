export type Verdict = 'AC' | 'SLOW' | 'WA' | 'TLE' | 'ILE' | 'MLE' | 'OLE' | 'RE' | 'CE' | 'RAN' | 'IE' | 'SKIP';

export const VERDICT_LABELS: Record<Verdict, string> = {
  AC: 'Accepted',
  SLOW: 'Accepted, but slow',
  WA: 'Wrong answer',
  TLE: 'Time limit exceeded',
  ILE: 'Idleness limit exceeded',
  MLE: 'Memory limit exceeded',
  OLE: 'Output limit exceeded',
  RE: 'Runtime error',
  CE: 'Compilation error',
  RAN: 'Ran without a check',
  IE: 'Judge error',
  SKIP: 'Stopped',
};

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
