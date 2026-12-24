import { LIMITS } from './limits';

export const STAGES = ['gen', 'brute', 'main', 'checker'] as const;

export type Stage = (typeof STAGES)[number];

const MATCHED = 0;
const STEP = 1;
const STAGE = 2;
const INPUT_BYTES = 3;
const HEADER_BYTES = 4 * 4;

const header = (progress: SharedArrayBuffer) => new Int32Array(progress, 0, HEADER_BYTES / 4);
const inputArea = (progress: SharedArrayBuffer) => new Uint8Array(progress, HEADER_BYTES);

export const createProgress = () => new SharedArrayBuffer(HEADER_BYTES + LIMITS.stressInputBytes);

export function progressWriter(progress: SharedArrayBuffer) {
  const h = header(progress);
  const kept = inputArea(progress);
  return {
    begin(stage: Stage) {
      Atomics.store(h, STAGE, STAGES.indexOf(stage));
      Atomics.add(h, STEP, 1);
    },
    keepInput(input: Uint8Array) {
      kept.set(input.subarray(0, kept.length));
      Atomics.store(h, INPUT_BYTES, Math.min(input.length, kept.length));
    },
    matched: (round: number) => Atomics.store(h, MATCHED, round),
  };
}

export function readProgress(progress: SharedArrayBuffer) {
  const h = header(progress);
  return { matched: Atomics.load(h, MATCHED), step: Atomics.load(h, STEP), stage: STAGES[Atomics.load(h, STAGE)] ?? 'gen' };
}

export const keptInput = (progress: SharedArrayBuffer) => inputArea(progress).slice(0, Atomics.load(header(progress), INPUT_BYTES));
