import type { Sampling } from '../core/protocol';
import { hotLines } from '../engine/code';
import { FUEL, type Moment, type Share } from '../engine/contract';
import { sampleWith } from '../engine/program';

const EVERY_MS = 0.25;
const FIRST_FUEL = 100_000;
const LEAST_FUEL = 1000;
const MOST_FUEL = 2 ** 30;
const ENDLESS_FUEL = 2 ** 31 - 1;
const FEW_SAMPLES = 20;

export function startSampling(exports: WebAssembly.Exports, isDeep: boolean, { linked, fileNames, fromMs, forMs }: Sampling, onEnough: (hot: Share[]) => void): () => Share[] {
  const fuel = exports[FUEL] as WebAssembly.Global;
  const spent = new Map<string, number>();
  let count = 0;
  const found = () => {
    const moments: Moment[] = [...spent].map(([stack, ms]) => ({ stack, ms }));
    return count < FEW_SAMPLES ? [] : hotLines(linked, isDeep, moments, fileNames);
  };
  const startedAt = performance.now();
  let last = startedAt;
  let given = FIRST_FUEL;
  sampleWith(exports, () => {
    const now = performance.now();
    if (last - startedAt >= fromMs) {
      const stack = String(new Error().stack);
      spent.set(stack, (spent.get(stack) ?? 0) + now - last);
      count++;
    }
    if (now - startedAt >= forMs) {
      fuel.value = ENDLESS_FUEL;
      onEnough(found());
      return;
    }
    const speed = (given - fuel.value) / Math.max(now - last, EVERY_MS / 100);
    given = Math.round(Math.min(MOST_FUEL, Math.max(LEAST_FUEL, speed * EVERY_MS * (0.5 + Math.random()))));
    fuel.value = given;
    last = performance.now();
  });
  fuel.value = given;
  return found;
}
