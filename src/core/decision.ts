const REJECTED = [1, 2, 4, 8];
const POINTS = 7;
const PARTIAL_FROM = 50;
const PARTIAL_TO = 250;

type Decision = 'accepted' | 'rejected' | 'partial' | 'failed';

export function decisionOf(exit: number): Decision {
  if (exit === 0) return 'accepted';
  if (REJECTED.includes(exit)) return 'rejected';
  return exit === POINTS || (exit >= PARTIAL_FROM && exit <= PARTIAL_TO) ? 'partial' : 'failed';
}
