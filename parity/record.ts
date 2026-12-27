import { execFileSync, spawnSync } from 'node:child_process';
import { existsSync, mkdtempSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { CORPUS } from './corpus.ts';

const STACK_KB = 256 * 1024;
const TIMEOUT_MS = 4000;
const COMPILERS: Record<string, string | undefined> = { 'c++20': process.env.GCC13, 'c++23': process.env.GCC14 };

const RESULTS = join('parity', 'gcc.json');

const only = process.argv.slice(2);
const dir = mkdtempSync(join(tmpdir(), 'parity-'));
const before: typeof programs = existsSync(RESULTS) ? JSON.parse(readFileSync(RESULTS, 'utf8')) : {};
const programs: Record<string, { gcc: string; runs: { ends: string; stdout: string }[] }> = {};

try {
  for (const { name, std, cases } of CORPUS) {
    const key = `${name} ${std}`;
    const known = before[key];
    if (only.length && !only.includes(name) && known) {
      programs[key] = known;
      continue;
    }
    const compiler = COMPILERS[std];
    if (!compiler) throw new Error('set GCC13 and GCC14 to g++ 13.2 and g++ 14.2, the versions that Codeforces uses');
    const program = join(dir, `${name}-${std}`);
    execFileSync(compiler, [`-std=${std}`, '-O2', '-w', '-DONLINE_JUDGE', join('parity', 'programs', `${name}.cpp`), '-o', program, '-static-libstdc++'], { stdio: 'inherit' });
    const runs = cases.map(({ input }) => {
      const ran = spawnSync('bash', ['-c', `ulimit -c 0 -s ${STACK_KB}; exec "$0"`, program], { input, encoding: 'utf8', timeout: TIMEOUT_MS, killSignal: 'SIGKILL' });
      const timedOut = (ran.error as NodeJS.ErrnoException | undefined)?.code === 'ETIMEDOUT';
      return { ends: timedOut ? 'never' : ran.signal ?? `exit ${ran.status}`, stdout: ran.stdout };
    });
    programs[key] = { gcc: execFileSync(compiler, ['-dumpfullversion'], { encoding: 'utf8' }).trim(), runs };
    console.log(`${key}: ${runs.map((r) => r.ends).join(', ')}`);
  }
} finally {
  rmSync(dir, { recursive: true, force: true });
}

writeFileSync(RESULTS, `${JSON.stringify(programs, null, 2)}\n`);
