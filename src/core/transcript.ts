import type { Side, Turn } from '../engine/contract';

export function exchangesOf(turns: Turn[]): Partial<Record<Side, Turn>>[] {
  const exchanges: Partial<Record<Side, Turn>>[] = [];
  for (const turn of turns) {
    const last = exchanges.at(-1);
    if (turn.from === 'interactor' && last && !last.interactor) last.interactor = turn;
    else exchanges.push({ [turn.from]: turn });
  }
  return exchanges;
}
