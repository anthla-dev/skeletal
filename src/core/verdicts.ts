import { VERDICT_LABELS, type Verdict } from '../engine/contract';

export { VERDICT_LABELS };

export const verdictTone = (v: Verdict) => v.toLowerCase();

export const isAccepted = (v: Verdict) => v === 'AC' || v === 'SLOW';

export const isFailure = (v: Verdict) => !isAccepted(v) && v !== 'RAN' && v !== 'SKIP';
