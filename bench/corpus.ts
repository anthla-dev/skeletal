export interface BenchProgram {
  name: string;
  input: () => string;
  sameAs?: string;
}

function randomInts(count: number, seed: number) {
  let s = seed >>> 0;
  const values: number[] = [];
  for (let i = 0; i < count; i++) {
    s ^= s << 13;
    s >>>= 0;
    s ^= s >>> 17;
    s ^= s << 5;
    s >>>= 0;
    values.push((s % 2_000_000_001) - 1_000_000_000);
  }
  return values;
}

export const CORPUS: BenchProgram[] = [
  { name: 'floyd-main', input: () => '800\n' },
  { name: 'floyd-helper', input: () => '800\n', sameAs: 'floyd-main' },
  { name: 'lcs-main', input: () => '5000\n' },
  { name: 'sieve', input: () => '10000000\n' },
  { name: 'sort', input: () => '3000000\n' },
  { name: 'read-ints', input: () => `700000\n${randomInts(700_000, 1).join(' ')}\n` },
  { name: 'write-lines', input: () => '2000000\n' },
  { name: 'set-ops', input: () => '1000000\n' },
  { name: 'hash-map', input: () => '2000000\n' },
  { name: 'recursion', input: () => '38\n' },
  { name: 'deep-recursion', input: () => '500000\n' },
  { name: 'matrix-mod', input: () => '500\n' },
  { name: 'grid-bfs', input: () => '3000\n' },
];
