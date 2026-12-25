interface Timing {
  program: string;
  label: string;
  nativeMs: number;
  browserMs: number;
}

export const MEASURED = 'Chrome 159 and GCC 13.3 on a 2.1 GHz Intel Xeon, in December 2026';

export const TIMINGS: readonly Timing[] = [
  { program: 'recursion', label: 'Recursive Fibonacci of 38', nativeMs: 65, browserMs: 109 },
  { program: 'floyd-main', label: 'Floyd–Warshall, 800 nodes', nativeMs: 314, browserMs: 523 },
  { program: 'floyd-helper', label: 'The same, in a function', nativeMs: 300, browserMs: 395 },
  { program: 'set-ops', label: '1,000,000 set operations', nativeMs: 405, browserMs: 520 },
  { program: 'sieve', label: 'Sieve up to 10,000,000, 8 times', nativeMs: 486, browserMs: 595 },
  { program: 'matrix-mod', label: 'Multiply 500 × 500 matrices', nativeMs: 154, browserMs: 188 },
  { program: 'grid-bfs', label: 'BFS on a 3,000 × 3,000 grid', nativeMs: 66, browserMs: 70 },
  { program: 'lcs-main', label: 'LCS of two 5,000-letter strings', nativeMs: 102, browserMs: 74 },
  { program: 'write-lines', label: 'Print 2,000,000 lines', nativeMs: 99, browserMs: 68 },
  { program: 'hash-map', label: '2,000,000 hash map updates', nativeMs: 313, browserMs: 201 },
  { program: 'read-ints', label: 'Read 700,000 integers', nativeMs: 58, browserMs: 36 },
  { program: 'sort', label: 'Sort 3,000,000 numbers', nativeMs: 242, browserMs: 147 },
];

export const ratio = ({ nativeMs, browserMs }: Timing) => browserMs / nativeMs;

export const times = (value: number) => `${value.toFixed(1)}×`;
