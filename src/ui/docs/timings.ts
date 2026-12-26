interface Timing {
  program: string;
  label: string;
  nativeMs: number;
  browserMs: number;
}

export const MEASURED = 'Chrome 159 and GCC 13.3 on a 2.1 GHz Intel Xeon, in December 2026';

export const TIMINGS: readonly Timing[] = [
  { program: 'recursion', label: 'Recursive Fibonacci of 38', nativeMs: 68, browserMs: 95 },
  { program: 'matrix-mod', label: 'Multiply 500 × 500 matrices', nativeMs: 146, browserMs: 190 },
  { program: 'floyd-helper', label: 'Floyd–Warshall, in a function', nativeMs: 291, browserMs: 372 },
  { program: 'set-ops', label: '1,000,000 set operations', nativeMs: 400, browserMs: 439 },
  { program: 'sieve', label: 'Sieve up to 10,000,000, 8 times', nativeMs: 471, browserMs: 465 },
  { program: 'floyd-main', label: 'Floyd–Warshall, 800 nodes', nativeMs: 367, browserMs: 352 },
  { program: 'grid-bfs', label: 'BFS on a 3,000 × 3,000 grid', nativeMs: 49, browserMs: 46 },
  { program: 'lcs-main', label: 'LCS of two 5,000-letter strings', nativeMs: 74, browserMs: 54 },
  { program: 'hash-map', label: '2,000,000 hash map updates', nativeMs: 252, browserMs: 174 },
  { program: 'write-lines', label: 'Print 2,000,000 lines', nativeMs: 91, browserMs: 62 },
  { program: 'read-ints', label: 'Read 700,000 integers', nativeMs: 56, browserMs: 33 },
  { program: 'sort', label: 'Sort 3,000,000 numbers', nativeMs: 237, browserMs: 129 },
];

export const ratio = ({ nativeMs, browserMs }: Timing) => browserMs / nativeMs;

export const times = (value: number) => `${value.toFixed(1)}×`;
