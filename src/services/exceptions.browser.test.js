import { describe, expect, it, vi } from 'vitest';
import { build, cases, check, judge, problem, results } from './runs.test-support.js';

const judged = async (source, tests, patch) => results(await judge(problem(source, { tests: cases(...tests), memoryLimitMb: 64, ...patch })));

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
    const ends = await judged(ENDS, ['0', '1', '2', '3', '4', '5'].map((kind) => [kind, null]));
    expect(ends.map(({ verdict }) => verdict)).toEqual(['OLE', 'RE', 'RE', 'TLE', 'RE', 'RAN']);
    expect(ends.slice(1, 3).map(({ reason }) => reason)).toEqual([expect.stringContaining('the recursion went as deep as Run can follow'), expect.stringContaining('64 MB stack')]);
    expect(ends[4]?.reason).toBe('exit code 7');
    expect(ends.slice(1).map(({ stdout }) => stdout)).toEqual(['', '', '', '', 'destroyed\n']);
  });

  it('can catch running out of memory, and get MLE if they don’t', async () => {
    const [caught, thrown] = await judged(MEMORY, [['1', '1'], ['0', null]]);
    expect(caught?.verdict).toBe('AC');
    expect(thrown?.verdict).toBe('MLE');
  });

  it('can be checkers, with testlib.h and without optimizing twice', async () => {
    const source = '#include <iostream>\nint main() { std::cout << std::cin.rdbuf(); }';
    const checked = await judged(source, [['07', '7'], ['8', '7'], ['seven', '7']], { checker: 'custom', files: { 'checker.cpp': CHECKER } });
    expect(checked.map(({ verdict, checkMessage }) => [verdict, checkMessage])).toEqual([
      ['AC', 'ok the same number'], ['WA', 'wrong answer another number'], ['WA', 'wrong answer not a number'],
    ]);
  });

  it('are checked while typing with the same result as a build', async () => {
    const source = '#include <bits/stdc++.h>\nint main() {\n  try { std::stoi("x"); } catch (const std::exception& e) { int unused; }\n  throw y;\n}\n';
    const found = await check(source, { std: 'c++20' });
    expect(found.map(({ line, severity }) => [line, severity])).toContainEqual([4, 'error']);
    expect(found.filter(({ severity }) => severity === 'error')).toHaveLength(1);
    expect((await build(source, { std: 'c++20' })).diagnostics).toEqual(found);
  });

  it('aren’t built for a browser that is too old, which can still run the rest', async () => {
    const old = vi.spyOn(WebAssembly, 'validate').mockReturnValue(false);
    const [thrown, plain] = [await build('int main() { throw 1; }\n'), await build('int main() { return 0; }\n')];
    old.mockRestore();
    expect([thrown.ok, thrown.reason]).toEqual([false, expect.stringMatching(/^this browser is too old for try, catch and throw/)]);
    expect(plain.ok).toBe(true);
  });
});
