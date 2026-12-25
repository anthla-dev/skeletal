interface Timing {
  program: string;
  label: string;
  nativeMs: number;
  browserMs: number;
}

export const MEASURED = 'Chrome 159 and GCC 13.3 on a 2.1 GHz Intel Xeon, in December 2026';

export const TIMINGS: readonly Timing[] = [
  { program: 'recursion', label: 'Recursive Fibonacci of 38', nativeMs: 65, browserMs: 183 },
  { program: 'sort', label: 'Sort 3,000,000 numbers', nativeMs: 197, browserMs: 522 },
  { program: 'write-lines', label: 'Print 2,000,000 lines', nativeMs: 74, browserMs: 117 },
  { program: 'floyd-main', label: 'Floyd–Warshall, 800 nodes', nativeMs: 249, browserMs: 379 },
  { program: 'floyd-helper', label: 'The same, in a function', nativeMs: 297, browserMs: 383 },
  { program: 'matrix-mod', label: 'Multiply 500 × 500 matrices', nativeMs: 150, browserMs: 187 },
  { program: 'set-ops', label: '1,000,000 set operations', nativeMs: 355, browserMs: 434 },
  { program: 'sieve', label: 'Sieve up to 10,000,000, 8 times', nativeMs: 466, browserMs: 482 },
  { program: 'grid-bfs', label: 'BFS on a 3,000 × 3,000 grid', nativeMs: 48, browserMs: 49 },
  { program: 'hash-map', label: '2,000,000 hash map updates', nativeMs: 175, browserMs: 158 },
  { program: 'lcs-main', label: 'LCS of two 5,000-letter strings', nativeMs: 68, browserMs: 54 },
  { program: 'read-ints', label: 'Read 700,000 integers', nativeMs: 52, browserMs: 40 },
];

export const ratio = ({ nativeMs, browserMs }: Timing) => browserMs / nativeMs;

export const times = (value: number) => `${value.toFixed(1)}×`;
