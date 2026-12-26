import { expect, it } from 'vitest';
import type { Side } from '../engine/contract';
import { exchangesOf } from './transcript';

it('puts an answer beside its question', () => {
  const said = (from: Side, text: string) => ({ from, text, bytes: text.length });
  const turns = [
    said('interactor', '10\n'), said('program', '? 5\n'), said('interactor', '10\n'), said('program', '? 7\n'), said('interactor', '14\n'), said('program', '! 7\n'),
  ];
  const rows = exchangesOf(turns).map((row) => [row.program?.text, row.interactor?.text]);
  expect(rows).toEqual([[undefined, '10\n'], ['? 5\n', '10\n'], ['? 7\n', '14\n'], ['! 7\n', undefined]]);
});
