import { describe, expect, it } from 'vitest';
import { TURNS_KEPT, TURN_BYTES, createTranscript, exchangesOf, readTranscript, transcriptWriter } from './transcript';

const encoder = new TextEncoder();

function talk() {
  const log = createTranscript();
  const program = transcriptWriter(log, 'program');
  const interactor = transcriptWriter(log, 'interactor');
  return {
    program: (text: string) => program(encoder.encode(text)),
    interactor: (text: string) => interactor(encoder.encode(text)),
    read: () => readTranscript(log),
  };
}

const said = ({ turns }: ReturnType<typeof readTranscript>) => turns.map(({ from, text }) => `${from}: ${text}`);

describe('the transcript of an interactive run', () => {
  it('is empty when nothing was printed', () => {
    const { program, read } = talk();
    program('');
    expect(read()).toEqual({ turns: [], earlier: 0 });
  });

  it('keeps the order across both programs, and joins what one prints without being interrupted', () => {
    const { program, interactor, read } = talk();
    interactor('10\n');
    program('? ');
    program('5\n');
    interactor('>\n');
    program('! 7\n');
    program('bye\n');
    expect(said(read())).toEqual(['interactor: 10\n', 'program: ? 5\n', 'interactor: >\n', 'program: ! 7\nbye\n']);
  });

  it('keeps the start of a long message, and how long it was', () => {
    const { program, interactor, read } = talk();
    interactor('7 '.repeat(TURN_BYTES));
    interactor('and more\n');
    program('ok\n');
    const [long, short] = read().turns;
    expect(long).toEqual({ from: 'interactor', text: '7 '.repeat(TURN_BYTES / 2), bytes: 2 * TURN_BYTES + 9 });
    expect(short).toEqual({ from: 'program', text: 'ok\n', bytes: 3 });
  });

  it('keeps the last messages of a long talk, without gaps', () => {
    const { program, interactor, read } = talk();
    const rounds = 3 * TURNS_KEPT + 17;
    for (let i = 0; i < rounds; i++) {
      program(`? ${i}\n`);
      interactor(`${i}\n`);
    }
    const { turns, earlier } = read();
    expect(turns).toHaveLength(2 * TURNS_KEPT);
    expect(earlier).toBe(2 * rounds - turns.length);
    expect(said({ turns: turns.slice(0, 2), earlier })).toEqual([`program: ? ${rounds - TURNS_KEPT}\n`, `interactor: ${rounds - TURNS_KEPT}\n`]);
    expect(turns.at(-1)).toMatchObject({ from: 'interactor', text: `${rounds - 1}\n` });
    program('!'.repeat(3 * TURN_BYTES));
    const later = read();
    expect(later.earlier).toBe(earlier + 1);
    expect(later.turns.slice(0, -1)).toEqual(turns.slice(1));
  });

  it('puts an answer beside its question', () => {
    const { program, interactor, read } = talk();
    interactor('10\n');
    for (const query of [5, 7]) {
      program(`? ${query}\n`);
      interactor(`${query * 2}\n`);
    }
    program('! 7\n');
    const rows = exchangesOf(read().turns).map((row) => [row.program?.text, row.interactor?.text]);
    expect(rows).toEqual([[undefined, '10\n'], ['? 5\n', '10\n'], ['? 7\n', '14\n'], ['! 7\n', undefined]]);
  });

  it('shows bytes that aren’t text as such, also where a message is cut inside a letter', () => {
    const { program, read } = talk();
    program(`${'a'.repeat(TURN_BYTES - 1)}é`);
    expect(read().turns[0]?.text).toBe(`${'a'.repeat(TURN_BYTES - 1)}\uFFFD`);
  });
});
