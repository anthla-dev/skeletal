const SIDES = ['program', 'interactor'] as const;

export type Side = (typeof SIDES)[number];

export interface Turn {
  from: Side;
  text: string;
  bytes: number;
}

export interface Transcript {
  turns: Turn[];
  earlier: number;
}

export const TURNS_KEPT = 256;
export const TURN_BYTES = 1024;

const NEXT_ORDER = 0;
const TURNS_TAKEN = 1;
const HEADER_BYTES = (TURNS_TAKEN + SIDES.length) * 4;
const NOTE_WORDS = 2;
const NOTES_BYTES = TURNS_KEPT * NOTE_WORDS * 4;
const TEXT_BYTES = TURNS_KEPT * TURN_BYTES;

export const createTranscript = () => new SharedArrayBuffer(HEADER_BYTES + SIDES.length * (NOTES_BYTES + TEXT_BYTES));

function areasOf(log: SharedArrayBuffer, from: Side) {
  const side = SIDES.indexOf(from);
  return {
    header: new Int32Array(log, 0, HEADER_BYTES / 4),
    taken: TURNS_TAKEN + side,
    notes: new Int32Array(log, HEADER_BYTES + side * NOTES_BYTES, NOTES_BYTES / 4),
    text: new Uint8Array(log, HEADER_BYTES + SIDES.length * NOTES_BYTES + side * TEXT_BYTES, TEXT_BYTES),
  };
}

export function transcriptWriter(log: SharedArrayBuffer, from: Side): (printed: Uint8Array) => void {
  const { header, taken, notes, text } = areasOf(log, from);
  let next = -1;
  let slot = 0;
  let bytes = 0;
  return (printed) => {
    if (!printed.length) return;
    if (Atomics.load(header, NEXT_ORDER) !== next) {
      const order = Atomics.add(header, NEXT_ORDER, 1);
      next = order + 1;
      slot = Atomics.load(header, taken) % TURNS_KEPT;
      bytes = 0;
      Atomics.store(notes, slot * NOTE_WORDS, order);
      Atomics.store(notes, slot * NOTE_WORDS + 1, 0);
      Atomics.add(header, taken, 1);
    }
    if (bytes < TURN_BYTES) text.set(printed.subarray(0, TURN_BYTES - bytes), slot * TURN_BYTES + bytes);
    bytes += printed.length;
    Atomics.store(notes, slot * NOTE_WORDS + 1, bytes);
  };
}

export function readTranscript(log: SharedArrayBuffer): Transcript {
  const decoder = new TextDecoder();
  const turns = SIDES.flatMap((from) => {
    const { header, taken, notes, text } = areasOf(log, from);
    return Array.from({ length: Math.min(Atomics.load(header, taken), TURNS_KEPT) }, (_, slot) => {
      const start = slot * TURN_BYTES;
      const bytes = Atomics.load(notes, slot * NOTE_WORDS + 1);
      return { order: Atomics.load(notes, slot * NOTE_WORDS), from, bytes, text: decoder.decode(text.slice(start, start + Math.min(bytes, TURN_BYTES))) };
    });
  }).sort((a, b) => a.order - b.order);
  return { turns: turns.map(({ from, text, bytes }) => ({ from, text, bytes })), earlier: turns[0]?.order ?? 0 };
}

export function exchangesOf(turns: Turn[]): Partial<Record<Side, Turn>>[] {
  const exchanges: Partial<Record<Side, Turn>>[] = [];
  for (const turn of turns) {
    const last = exchanges.at(-1);
    if (turn.from === 'interactor' && last && !last.interactor) last.interactor = turn;
    else exchanges.push({ [turn.from]: turn });
  }
  return exchanges;
}
