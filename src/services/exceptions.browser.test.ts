import { describe, expect, it, vi } from 'vitest';
import { parseDiagnostics } from '../core/diagnostics';
import { TOOLS_CACHE } from '../core/kept-files';
import type { TestCase } from '../core/problem';
import type { CaseResult, RunEvent } from '../core/run';
import { checkArgs, clangArgs } from '../core/toolchain';
import { check, compile, filesFor } from './compiler';
import { startRun } from './judge';

type Request = Parameters<typeof startRun>[0];

function judge(source: string, tests: Omit<TestCase, 'id'>[], patch: Partial<Request> = {}): Promise<CaseResult[]> {
  return new Promise((resolve, reject) => {
    const results: CaseResult[] = [];
    const cases = tests.map((test, i) => ({ ...test, id: `c${i}` }));
    startRun({ std: 'c++23', source, tests: cases, timeLimitMs: 2000, memoryLimitMb: 64, checker: 'tokens', eps: 0, files: {}, ...patch }, (event: RunEvent) => {
      if (event.type === 'caseFinished') results.push(event.result);
      if (event.type === 'compiled' && !event.result.ok) reject(new Error(event.result.reason ?? event.result.output));
      if (event.type === 'failed') reject(new Error(event.message));
      if (event.type === 'finished') resolve(results);
    });
  });
}

const run = (input: string, expected: string | null = null) => ({ input, expected });

const ENDS = `#include <bits/stdc++.h>
using namespace std;
struct Told { ~Told() { cout << "destroyed" << endl; } };
char *volatile sink;
int deep(int d) { char big[65536]; sink = big; big[0] = (char)d; return deep(d + 1) + sink[1]; }
int endless(vector<int>& seen, int x) { seen.push_back(x); int below = endless(seen, x + 1); seen.pop_back(); return below + 1; }
void act(int kind) {
  Told told;
  vector<int> seen;
  string line(1 << 20, 'x');
  volatile unsigned long long x = 0;
  if (kind == 0) for (;;) cout << line << endl;
  if (kind == 1) cout << endless(seen, 0);
  if (kind == 2) cout << deep(0);
  if (kind == 3) for (;;) x = x + 1;
  if (kind == 4) exit(7);
}
int main() {
  int kind;
  cin >> kind;
  try { act(kind); } catch (...) { cout << "caught" << endl; }
}`;

const MEMORY = `#include <bits/stdc++.h>
using namespace std;
int main() {
  bool caught;
  cin >> caught;
  list<vector<char>> blocks;
  try {
    for (;;) blocks.emplace_back(1 << 20, 'x');
  } catch (const bad_alloc&) {
    if (!caught) throw;
    cout << (blocks.size() > 30 && blocks.size() < 64) << endl;
  }
}`;

const CHECKER = `#include "testlib.h"
int main(int argc, char* argv[]) {
  registerTestlibCmd(argc, argv);
  try {
    if (stoi(ouf.readToken()) != stoi(ans.readToken())) throw 1;
  } catch (const std::invalid_argument&) {
    quitf(_wa, "not a number");
  } catch (int) {
    quitf(_wa, "another number");
  }
  quitf(_ok, "the same number");
}`;

describe('programs with exceptions, in this browser', () => {
  it('can’t catch the end that the judge gives them', async () => {
    const results = await judge(ENDS, ['0', '1', '2', '3', '4', '5'].map((kind) => run(kind)));
    expect(results.map(({ verdict }) => verdict)).toEqual(['OLE', 'RE', 'RE', 'TLE', 'RE', 'RAN']);
    expect(results.slice(1, 3).map(({ reason }) => reason)).toEqual([expect.stringContaining('the recursion went as deep as Run can follow'), expect.stringContaining('64 MB stack')]);
    expect(results[4]?.reason).toBe('exit code 7');
    expect(results.slice(1).map(({ stdout }) => stdout)).toEqual(['', '', '', '', 'destroyed\n']);
  });

  it('can catch running out of memory, and get MLE if they don’t', async () => {
    const [caught, thrown] = await judge(MEMORY, [run('1', '1'), run('0')]);
    expect(caught?.verdict).toBe('AC');
    expect(thrown?.verdict).toBe('MLE');
  });

  it('can be checkers, with testlib.h and without optimizing twice', async () => {
    const source = '#include <iostream>\nint main() { std::cout << std::cin.rdbuf(); }';
    const results = await judge(source, [run('07', '7'), run('8', '7'), run('seven', '7')], { checker: 'custom', files: { 'checker.cpp': CHECKER } });
    expect(results.map(({ verdict, checkMessage }) => [verdict, checkMessage])).toEqual([
      ['AC', 'ok the same number'], ['WA', 'wrong answer another number'], ['WA', 'wrong answer not a number'],
    ]);
  });

  it('are checked while typing with the same result as a build', async () => {
    const source = '#include <bits/stdc++.h>\nint main() {\n  try { std::stoi("x"); } catch (const std::exception& e) { int unused; }\n  throw y;\n}\n';
    const checked = await check(source, checkArgs('c++20')).result;
    const built = await compile(source, clangArgs(256, 'c++20')).result;
    const found = parseDiagnostics(checked?.log ?? '');
    expect(found.map(({ line, severity }) => [line, severity])).toContainEqual([4, 'error']);
    expect(found.filter(({ severity }) => severity === 'error')).toHaveLength(1);
    expect(parseDiagnostics(built.log)).toEqual(found);
  });

  it('start early only once the browser has the files that they need', async () => {
    const plain = '#include <bits/stdc++.h>\nint main() {}\n';
    const throws = '#include <bits/stdc++.h>\nint main() { try { std::stoi("x"); } catch (...) {} }\n';
    const pbds = '#include <bits/extc++.h>\nint main() {}\n';
    const names = (source: string) => filesFor({ source, std: 'c++23', files: {} }).map((file) => file.split('/').at(-1)?.replace(/-[\da-f]{16}/, '')).sort();
    const shared = ['libc++.a', 'libc++abi.a', 'llvm-resources.tar', 'llvm.core.wasm'];
    expect(names(plain)).toEqual([...shared, 'stdc++-c++23.pch']);
    expect(names(throws)).toEqual([...shared, 'exceptions.o', 'libunwind.a', 'stdc++-c++23-with-exceptions.pch'].sort());
    expect(names(pbds)).toEqual([...shared, 'pb_ds.json', 'stdc++-c++23.pch']);
    const kept = await caches.open(TOOLS_CACHE);
    for (const source of [plain, throws, pbds]) {
      expect((await compile(source, clangArgs(256, 'c++23')).result).ok).toBe(true);
      const needed = filesFor({ source, std: 'c++23', files: {} });
      await expect.poll(async () => (await Promise.all(needed.map((file) => kept.match(file)))).filter((file) => !file)).toEqual([]);
    }
  });

  it('aren’t built for a browser that is too old, which can still run the rest', async () => {
    const old = vi.spyOn(WebAssembly, 'validate').mockReturnValue(false);
    const build = (source: string) => compile(source, clangArgs(256, 'c++23')).result;
    const [thrown, plain] = [await build('int main() { throw 1; }\n'), await build('int main() { return 0; }\n')];
    old.mockRestore();
    expect([thrown.ok, thrown.reason]).toEqual([false, expect.stringMatching(/^this browser is too old for try, catch and throw/)]);
    expect(plain.ok).toBe(true);
  });
});
