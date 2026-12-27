import { execFileSync, spawnSync } from 'node:child_process';
import { appendFileSync, mkdirSync, mkdtempSync, readFileSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { expect, test } from '@playwright/test';
import { CORPUS } from '../bench/corpus';
import { LIMITS } from '../src/engine/constants.js';
import { caseTimes, openProblem, runAll } from './support';

const RUNS = 3;
const WITH_ALL_THE_STACK = 'ulimit -s "$(ulimit -H -s)"; exec "$0"';
const SAME_SHAPE_SPREAD = 1.35;

interface Row {
  name: string;
  nativeMs: number;
  browserMs: number;
  ratio: number;
}

const median = (xs: number[]) => [...xs].sort((a, b) => a - b)[Math.floor(xs.length / 2)] ?? Number.NaN;

function nativeMs(binary: string, input: string) {
  const times: number[] = [];
  for (let i = 0; i < RUNS; i++) {
    const t0 = performance.now();
    const run = spawnSync('sh', ['-c', WITH_ALL_THE_STACK, binary], { input, maxBuffer: 256 * 1024 * 1024 });
    if (run.status !== 0) throw new Error(`${binary} exited with ${run.status}`);
    times.push(performance.now() - t0);
  }
  return median(times);
}

const rows: Row[] = [];
const work = mkdtempSync(join(tmpdir(), 'skeletal-bench-'));

test.describe.configure({ mode: 'serial' });

for (const program of CORPUS) {
  test(program.name, async ({ page }) => {
    const source = readFileSync(join('bench', 'programs', `${program.name}.cpp`), 'utf8');
    const input = program.input();
    const binary = join(work, program.name);
    execFileSync('g++', ['-O2', '-std=c++23', '-o', binary, join('bench', 'programs', `${program.name}.cpp`)]);
    const native = nativeMs(binary, input);
    await openProblem(page, {
      source,
      timeLimitMs: LIMITS.maxTimeMs,
      tests: Array.from({ length: RUNS }, () => ({ input })),
    });
    await runAll(page);
    const times = await caseTimes(page);
    expect(times).toHaveLength(RUNS);
    const browser = median(times);
    rows.push({ name: program.name, nativeMs: native, browserMs: browser, ratio: browser / native });
  });
}

test.afterAll(() => {
  const table = [
    '| Program | Native g++ -O2 | Skeletal | Ratio |',
    '| --- | ---: | ---: | ---: |',
    ...rows.map((r) => `| ${r.name} | ${r.nativeMs.toFixed(0)} ms | ${r.browserMs.toFixed(0)} ms | ${r.ratio.toFixed(2)}× |`),
    '',
    `Time allowance: ${LIMITS.timeAllowance}×. Worst ratio: ${Math.max(...rows.map((r) => r.ratio)).toFixed(2)}×.`,
  ].join('\n');
  mkdirSync('test-results', { recursive: true });
  writeFileSync(join('test-results', 'bench.md'), `${table}\n`);
  if (process.env.GITHUB_STEP_SUMMARY) appendFileSync(process.env.GITHUB_STEP_SUMMARY, `${table}\n`);
  console.log(table);
});

test('every program fits the time allowance, and the same algorithm times the same however it is written', () => {
  expect(rows).toHaveLength(CORPUS.length);
  for (const row of rows) expect(row.ratio, `${row.name} ran ${row.ratio.toFixed(2)}× native`).toBeLessThanOrEqual(LIMITS.timeAllowance);
  for (const program of CORPUS.filter((p) => p.sameAs)) {
    const a = rows.find((r) => r.name === program.name);
    const b = rows.find((r) => r.name === program.sameAs);
    expect(a && b && Math.max(a.browserMs, b.browserMs) / Math.min(a.browserMs, b.browserMs)).toBeLessThanOrEqual(SAME_SHAPE_SPREAD);
  }
});
