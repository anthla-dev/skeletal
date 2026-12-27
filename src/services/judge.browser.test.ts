import { describe, expect, it, vi } from 'vitest';
import { LIMITS } from '../core/limits';
import type { TestCase } from '../core/problem';
import type { CaseResult, RunEvent } from '../core/run';
import { clangArgs } from '../core/toolchain';
import { compile } from './compiler';
import { newControl } from './control';
import { startRun } from './judge';
import { run } from './runner';

const STOPPED_LOOPS_RUN_ON_MS = 2100;
const MOST_SPREAD = 1.6;
const MOST_TRIES = 6;

type Request = Parameters<typeof startRun>[0];

const request = (source: string, tests: TestCase[], patch: Partial<Request> = {}): Request => ({
  std: 'c++23', source, tests, timeLimitMs: 2000, memoryLimitMb: 256, checker: 'tokens', eps: 1e-6, files: {}, ...patch,
});

const cases = (...inputs: [string, string | null][]): TestCase[] => inputs.map(([input, expected], i) => ({ id: `c${i}`, input, expected }));

function judge(r: Request, onEvent: (event: RunEvent, cancel: () => void) => void = () => {}): Promise<RunEvent[]> {
  return new Promise((resolve) => {
    const events: RunEvent[] = [];
    const handle = startRun(r, (event) => {
      events.push(event);
      onEvent(event, () => handle.cancel());
      if (event.type === 'finished' || event.type === 'failed') resolve(events);
    });
  });
}

const results = (events: RunEvent[]): CaseResult[] =>
  events.flatMap((e) => (e.type === 'caseFinished' ? [e.result] : []));

const sampled = (events: RunEvent[]) => events.flatMap((e) => (e.type === 'sampled' ? [[e.id, e.hot] as const] : []));

const summary = (events: RunEvent[]) => events.find((e) => e.type === 'finished');

const SUM = `#include <bits/stdc++.h>
int main() { long long a, b; std::cin >> a >> b; std::cout << a + b << '\\n'; }`;

describe('the judge, running real programs in this browser', () => {
  it('accepts right answers and shows where a wrong one differs', async () => {
    const events = await judge(request(SUM, cases(['1 2', '3'], ['5 5', '11'])));
    const [right, wrong] = results(events);
    expect(right?.verdict).toBe('AC');
    expect(wrong?.verdict).toBe('WA');
    expect(wrong?.diff?.rows.some((row) => row.differs && row.expected === '11' && row.actual === '10')).toBe(true);
    expect(summary(events)).toMatchObject({ summary: { verdict: 'WA', passed: 1, total: 2 } });
  });

  it('reports a compile error once, with the line it is on', async () => {
    const events = await judge(request('int main() { return x; }\n', cases(['', null])));
    const compiled = events.find((e) => e.type === 'compiled');
    expect(compiled?.type === 'compiled' && compiled.result.ok).toBe(false);
    expect(compiled?.type === 'compiled' && compiled.result.diagnostics[0]?.line).toBe(1);
    expect(summary(events)).toMatchObject({ summary: { verdict: 'CE' } });
  });

  it('accepts a right answer over the time limit as slow, and says so for a case that is only run', async () => {
    const source = `#include <bits/stdc++.h>
int main() { using clock = std::chrono::steady_clock; auto end = clock::now() + std::chrono::milliseconds(300); while (clock::now() < end); std::cout << 7; }`;
    const events = await judge(request(source, cases(['', '7'], ['', null], ['', '8']), { timeLimitMs: 200 }));
    const [slow, ran, wrong] = results(events);
    expect(slow).toMatchObject({ verdict: 'SLOW', reason: expect.stringMatching(/^took \d+ ms, over the time limit of 200 ms/), checkMessage: '1 token match' });
    expect(ran).toMatchObject({ verdict: 'RAN', reason: expect.stringMatching(/^no expected output to compare against; took/) });
    expect(wrong).toMatchObject({ verdict: 'WA', reason: '' });
    expect(summary(events)).toMatchObject({ summary: { passed: 1, total: 3, firstFailed: 'c2' } });
  });

  it('stops an endless loop at the time limit', async () => {
    const source = 'int main() { volatile unsigned long long x = 0; for (;;) x++; }';
    const [result] = results(await judge(request(source, cases(['', null]), { timeLimitMs: 100 })));
    expect(result?.verdict).toBe('TLE');
  });

  it('says which lines took the time, once in a run and also in deep recursion', async () => {
    const source = `#include <bits/stdc++.h>
#include "slow.h"
int deep(int left) {
  if (left > 0) return deep(left - 1) + 1;
  for (volatile int spin = 0;; spin++) {}
}
int main() {
  int kind; std::cin >> kind;
  std::vector<int> v(200000, kind);
  if (kind == 1) std::cout << deep(100000);
  if (kind == 2) for (;;) v[7] += slow(v);
}`;
    const files = { 'slow.h': 'inline int slow(const std::vector<int>& v) {\n  int sum = 0;\n  for (int x : v) sum = (sum ^ x) * 31;\n  return sum;\n}\n' };
    const events = await judge(request(source, cases(['0', null], ['1', null], ['2', null]), { files, timeLimitMs: 500 }));
    expect(results(events).map((r) => r.verdict)).toEqual(['RAN', 'TLE', 'TLE']);
    expect(events.map((e) => e.type).slice(5, 9)).toEqual(['sampling', 'sampled', 'caseStarted', 'caseFinished']);
    expect(sampled(events)).toEqual([['c1', [{ line: 5, to: 5, exact: true }]]]);
    const again = await judge(request(source, cases(['2', null]), { files, timeLimitMs: 500 }));
    expect(sampled(again)).toEqual([['c0', [{ file: 'slow.h', line: 3, to: 3, exact: true }]]]);
  });

  it('names the crash: division by zero, a failed assert and a blown stack', async () => {
    const source = `#include <bits/stdc++.h>
char *volatile sink;
int deep(int d) { char buf[65536]; sink = buf; buf[0] = (char)d; if (d == 0) return 1; int r = deep(d - 1); buf[1] = (char)r; return buf[1] + 1; }
int main() { int kind; std::cin >> kind; volatile int zero = 0;
  if (kind == 0) return 10 / zero;
  if (kind == 1) assert(kind == 2);
  return deep(2000); }`;
    const crashes = results(await judge(request(source, cases(['0', null], ['1', null], ['2', null]), { memoryLimitMb: 64 })));
    expect(crashes.map((r) => r.verdict)).toEqual(['RE', 'RE', 'RE']);
    expect(crashes[0]?.reason).toContain('SIGFPE');
    expect(crashes[1]?.reason).toContain('SIGABRT');
    expect(crashes[2]?.reason).toContain('stack overflow');
    expect(crashes.map((r) => r.crash?.map(({ line }) => line))).toEqual([[5], [6], [3]]);
  });

  it('says on which line of which file it crashed, and nothing about a case that didn’t', async () => {
    const files = { 'tree.h': 'struct Tree { int* values; };\n__attribute__((noinline)) inline void grow(Tree& tree, int at) {\n  tree.values[at]++;\n}\n' };
    const source = `#include <bits/stdc++.h>
#include "tree.h"
int main() {
  int kind; std::cin >> kind;
  if (kind == 0) { Tree empty{nullptr}; grow(empty, 5); }
  if (kind == 1) return 3;
  while (kind == 4) std::cout << "again" << std::endl;
  std::vector<int> v(2000, kind);
  if (kind == 2) for (;;) v.resize(v.size() * 2);
  std::cout << v[5];
}`;
    const inputs = cases(['0', null], ['1', null], ['2', null], ['3', '3'], ['4', null]);
    const [none, exits, memory, fine, endless] = results(await judge(request(source, inputs, { files, memoryLimitMb: 64, timeLimitMs: 10_000 })));
    expect(none).toMatchObject({ verdict: 'RE', reason: expect.stringContaining('null pointer'), crash: [{ file: 'tree.h', line: 3, exact: true }, { line: 5, exact: true }] });
    expect(memory).toMatchObject({ verdict: 'MLE', crash: [{ line: 9, exact: true }] });
    expect(endless).toMatchObject({ verdict: 'OLE', crash: [{ line: 7, exact: true }] });
    expect([exits?.verdict, exits?.crash, fine?.verdict, fine?.crash]).toEqual(['RE', [], 'AC', []]);
  });

  it('names no other line of a program that is all in main', async () => {
    const source = `#include <bits/stdc++.h>
using namespace std;
int main(int count, char** names) {
  ifstream in(names[count - 1]); int kind = 0; in >> kind;
  int asked; cin >> asked;
  int* volatile wild = (int*)(1u << 31);
  if (kind == 0) cout << *wild << endl;
  cout << kind << endl;
}`;
    const [result] = results(await judge(request(source, cases(['5', null]))));
    expect(result).toMatchObject({ verdict: 'RE', crash: [{ line: 7, exact: true }] });
  });

  describe('deep recursion', () => {
    const WALK = `#include <bits/stdc++.h>
using namespace std;
int main() {
    int n, kind;
    cin >> n >> kind;
    vector<vector<int>> graph(n);
    for (int i = 1; i < n; i++) graph[i - 1].push_back(i), graph[i].push_back(i - 1);
    vector<int> size(n);
    auto dfs = [&](auto&& self, int at, int parent) -> void {
        size[at] = 1;
        if (kind == 1 && at == n - 1) { cout << "from the bottom" << endl; exit(0); }
        if (kind == 2 && at == n - 1) abort();
        for (int next : graph[at]) if (next != parent) self(self, next, at), size[at] += size[next];
    };
    for (int turn = 0; turn < (kind == 3 ? 3 : 1); turn++) dfs(dfs, 0, -1);
    cout << size[0] << endl;
}`;
    const ENDLESS = '#include <iostream>\nint go(int n) { return go(n ^ 5) * 3 + n; }\nint main() { int n; std::cin >> n; std::cout << go(n); }';

    it('goes a million calls down three times, and out again in any way a program can', async () => {
      const events = await judge(request(WALK, cases(['1000 0', '1000'], ['1000000 3', '1000000'], ['300000 1', 'from the bottom'], ['300000 2', null])));
      expect(results(events).map((r) => [r.verdict, r.reason])).toEqual([['AC', ''], ['AC', ''], ['AC', ''], ['RE', expect.stringContaining('SIGABRT')]]);
      expect(results(events).at(-1)?.crash?.map(({ line }) => line)).toEqual([12, 13]);
    });

    it('is said to use as much memory as on a single stack', async () => {
      const source = `#include <iostream>
int down(int n) { return n ? (down(n - 1) ^ n) + 1 : 0; }
int main() { int n; std::cin >> n; std::cout << (down(n) != 0); }`;
      const [shallow, deep] = results(await judge(request(source, cases(['1000', '1'], ['300000', '1']))));
      expect([shallow?.verdict, deep?.verdict, deep?.memoryKb]).toEqual(['AC', 'AC', shallow?.memoryKb]);
    });

    it('is the same for every kind of function, whatever it takes and returns', async () => {
      const everyKind = `#include <bits/stdc++.h>
using namespace std;
using u64 = unsigned long long;
struct Node { virtual ~Node() = default; virtual double value(int depth) const = 0; };
struct Leaf : Node { double value(int depth) const override { return depth * 0.5; } };
struct Inner : Node {
  unique_ptr<Node> child;
  double value(int depth) const override { return child->value(depth + 1) + 1; }
};
int odd(int n);
int even(int n) { return n == 0 ? 1 : odd(n - 1) + 1; }
int odd(int n) { return n == 0 ? 0 : even(n - 1) + 2; }
u64 wide(u64 a, float b, double c, unsigned d, short e, bool f, char g, u64 h) {
  if (d == 0) return a + (u64)b + (u64)c + (u64)e + f + (u64)g + h;
  u64 below = wide(a * 3 + 1, b + 1, c * 0.5 + d, d - 1, (short)(e + 1), !f, g ^ 1, h - a);
  return below ^ (a + d);
}
void quiet(vector<int>& seen, int at) {
  if (at == (int)seen.size()) return;
  seen[at] = at;
  quiet(seen, at + 1);
  seen[at] += at ? seen[at - 1] : 0;
}
int main() {
  int n;
  cin >> n;
  function<int(int)> down = [&](int k) { return k ? down(k - 1) + 1 : 0; };
  auto self = [&](auto&& me, int k) -> int { return k ? me(me, k - 1) + 1 : 0; };
  unique_ptr<Node> tree = make_unique<Leaf>();
  for (int i = 0; i < n; i++) {
    auto above = make_unique<Inner>();
    above->child = move(tree);
    tree = move(above);
  }
  vector<int> seen(n);
  quiet(seen, 0);
  cout << down(n) << ' ' << self(self, n) << ' ' << even(n) << ' ' << odd(n) << ' ' << wide(7, 0.25f, 1e6, n, -3, true, 'x', 1ULL << 60) << ' '
       << tree->value(0) << ' ' << accumulate(seen.begin(), seen.end(), 0LL) << endl;
}`;
      const wide = (n: number) => {
        let [a, b, c, e, f, g, h] = [7n, 0.25, 1e6, -3, true, 120, 1n << 60n];
        const above: bigint[] = [];
        for (let d = n; d > 0; d--) {
          above.push(a + BigInt(d));
          [a, b, c, e, f, g, h] = [BigInt.asUintN(64, a * 3n + 1n), Math.fround(b + 1), c * 0.5 + d, ((e + 1) << 16) >> 16, !f, g ^ 1, h - a];
        }
        const last = a + BigInt(Math.trunc(b)) + BigInt(Math.trunc(c)) + BigInt(e) + BigInt(f) + BigInt(g) + h;
        return BigInt.asUintN(64, above.reduceRight((below, own) => below ^ own, last));
      };
      const answer = (n: number) => [n, n, 1 + 1.5 * n, 1.5 * n, wide(n), 1.5 * n, (n - 1) ** 2].join(' ');
      const events = await judge(request(everyKind, cases(...[300, 100_000].map((n): [string, string] => [`${n}`, answer(n)])), { eps: 1e-6 }));
      expect(results(events).map((r) => [r.verdict, r.reason, r.stdout])).toEqual([300, 100_000].map((n) => ['AC', '', `${answer(n)}\n`]));
    });

    it('says when it may never end, instead of waiting for the time limit', async () => {
      const [result] = results(await judge(request(ENDLESS, cases(['3', null]), { timeLimitMs: 10_000 })));
      expect(result).toMatchObject({ verdict: 'RE', reason: expect.stringMatching(/^stack overflow: .* it may never end$/) });
      expect(result?.timeMs).toBeLessThan(5000);
      expect(result?.crash).toEqual([{ line: 2, exact: true }]);
    });

    it('works on both sides of an interactive problem', async () => {
      const talker = '#include <iostream>\nint down(int n) { return n ? (down(n - 1) ^ n) + 1 : 0; }\nint main() { int n; std::cin >> n; std::cout << down(n) << std::endl; }';
      const interactor = `#include <bits/stdc++.h>
int down(int n) { return n ? (down(n - 1) ^ n) + 1 : 0; }
int main(int, char** argv) {
    int n, said;
    std::ifstream(argv[1]) >> n;
    std::cout << n << std::endl;
    std::cin >> said;
    std::cerr << (said == down(n) ? "same" : "different");
    return said != down(n);
}`;
      const [result] = results(await judge(request(talker, cases(['300000', null]), { checker: 'interactive', files: { 'interactor.cpp': interactor } })));
      expect(result).toMatchObject({ verdict: 'AC', checkMessage: 'same' });
    });

    it('works in a checker', async () => {
      const checker = `#include <bits/stdc++.h>
int down(int n) { return n ? (down(n - 1) ^ n) + 1 : 0; }
int main(int, char** argv) { int n, said; std::ifstream(argv[1]) >> n; std::ifstream(argv[2]) >> said; return said == n && down(n) ? 0 : 1; }`;
      const [result] = results(await judge(request('#include <iostream>\nint main() { int n; std::cin >> n; std::cout << n; }', cases(['300000', null]), { checker: 'custom', files: { 'checker.cpp': checker } })));
      expect(result?.verdict).toBe('AC');
    });

    it('stops with the run', async () => {
      const spins = 'int go(int n) { if (!n) for (volatile int i = 0;; i = i + 1); return go(n - 1) ^ n; }\nint main() { return go(100000); }';
      const events = await judge(request(spins, cases(['', null], ['', null]), { timeLimitMs: 10_000 }), (event, cancel) => {
        if (event.type === 'caseStarted') setTimeout(cancel, 1500);
      });
      expect(results(events).map((r) => r.verdict)).toEqual(['SKIP', 'SKIP']);
    });
  });

  it('gives MLE when the program allocates past the memory limit', async () => {
    const source = `#include <bits/stdc++.h>
int main() { std::vector<std::vector<int>> keep; for (int i = 0; i < 1000; i++) keep.emplace_back(1 << 20, i); std::cout << keep.size(); }`;
    const [result] = results(await judge(request(source, cases(['', null]), { memoryLimitMb: 64 })));
    expect(result?.verdict).toBe('MLE');
  });

  it('keeps the end of standard error, so a program that prints a lot of debugging still gets the right verdict and reason', async () => {
    const noisy = (end: string) => `#include <bits/stdc++.h>
int main() { int kind; std::cin >> kind; for (int i = 0; i < 60000; i++) std::cerr << "debug line " << i << '\\n'; ${end} }`;
    const [memory] = results(await judge(request(noisy('std::vector<std::vector<int>> keep; for (;;) keep.emplace_back(1 << 20, kind);'), cases(['1', null]), { memoryLimitMb: 64 })));
    expect(memory?.verdict).toBe('MLE');
    const [failed] = results(await judge(request(noisy('std::cerr << "no path found"; return 3;'), cases(['1', null]))));
    expect(failed?.reason).toBe('exit code 3: no path found');
    expect(failed?.stderrTruncated).toBe(true);
  });

  it('holds a program to 256 KB of standard error, even in one huge write', async () => {
    const source = '#include <cstdio>\n#include <cstring>\nstatic char big[64 << 20];\nint main() { memset(big, 65, sizeof big); fwrite(big, 1, sizeof big, stderr); }\n';
    const built = await compile(source, clangArgs(256, 'c++23')).result;
    const job = { input: new Uint8Array(0), outputLimit: 1024, keepStdout: 1024, expected: null, checker: 'tokens' as const, eps: 1e-6, sources: [] };
    const { stderr, exit } = await run(newControl(), built.program!, job, { killAfterMs: 10_000, isMeasured: false });
    expect([exit, stderr.length]).toEqual([0, 256 * 1024]);
  });

  it.each([50, 200, 600])('skips the rest of the cases once the run is stopped, %i ms into the first', async (ms) => {
    const source = 'int main() { volatile unsigned long long x = 0; for (;;) x++; }';
    const events = await judge(request(source, cases(['', null], ['', null]), { timeLimitMs: 10_000 }), (event, cancel) => {
      if (event.type === 'caseStarted') setTimeout(cancel, ms);
    });
    expect(results(events).map((r) => r.verdict)).toEqual(['SKIP', 'SKIP']);
  });

  it('says a run stopped while compiling was stopped, not that the code failed to compile', async () => {
    const events: RunEvent[] = [];
    await new Promise<void>((resolve) => {
      const handle = startRun(request('#include <bits/stdc++.h>\nint main() { std::cout << 31337; }\n', cases(['', null], ['', null])), (event) => {
        events.push(event);
        if (event.type === 'finished' || event.type === 'failed') resolve();
      });
      setTimeout(handle.cancel, 50);
    });
    expect(events.map((e) => e.type)).toEqual(['caseFinished', 'caseFinished', 'finished']);
    expect(results(events).map((r) => r.verdict)).toEqual(['SKIP', 'SKIP']);
    expect(summary(events)).toMatchObject({ summary: { verdict: 'SKIP', passed: 0, total: 2, firstFailed: null } });
  });

  it('times loops in main like loops in a helper, right after a build, after a small case and in a second run', async () => {
    const newProgram = (helper: boolean) => `#include <bits/stdc++.h>
int d[605][605];
${helper ? '__attribute__((noinline)) void relax(int n, int k) { for (int i = 0; i < n; i++) for (int j = 0; j < n; j++) d[i][j] = std::min(d[i][j], d[i][k] + d[k][j]); }' : ''}
int main() { int n; std::cin >> n; unsigned s = ${Math.floor(Math.random() * 2 ** 31)};
  for (int i = 0; i < n; i++) for (int j = 0; j < n; j++) { s = s * 1103515245u + 12345u; d[i][j] = i == j ? 0 : (int)((s >> 8) % 1000) + 1; }
  for (int k = 0; k < n; k++) ${helper ? 'relax(n, k);' : 'for (int i = 0; i < n; i++) for (int j = 0; j < n; j++) d[i][j] = std::min(d[i][j], d[i][k] + d[k][j]);'}
  long long sum = 0; for (int i = 0; i < n; i++) for (int j = 0; j < n; j++) sum += d[i][j]; std::cout << sum << '\\n'; }`;
    const run600 = async (source: string, tests: TestCase[]) =>
      results(await judge(request(source, tests))).filter((_, i) => tests[i]?.input === '600').map((r) => r.timeMs ?? Number.NaN);
    const times = async (helper: boolean) => {
      const afterABuild = await run600(newProgram(helper), cases(['600', null], ['600', null]));
      const source = newProgram(helper);
      await judge(request(source, cases(['2', null])));
      return [...afterABuild, ...await run600(source, cases(['2', null], ['600', null], ['600', null]))];
    };
    const bothTimes = async () => [...await times(false), ...await times(true)];
    const spread = (all: number[]) => Math.max(...all) / Math.min(...all);
    await new Promise((resolve) => setTimeout(resolve, STOPPED_LOOPS_RUN_ON_MS));
    let best = await bothTimes();
    for (let tries = 1; tries < MOST_TRIES && spread(best) >= MOST_SPREAD; tries++) {
      const again = await bothTimes();
      best = best.map((ms, position) => Math.min(ms, again[position]!));
    }
    expect(spread(best), `best times in ms, first in main and then in a helper: ${best.join(', ')}`).toBeLessThan(MOST_SPREAD);
  });

  it.each([
    ['1 2', 2],
    ['30 30', 3],
    ['30 90', 4],
    ['300 300', 3],
    ['30 300', 4],
    ['300 30', 3],
  ])('runs a case again only if it takes much longer than the ones before: %s ms', { retry: 2 }, async (times, runs) => {
    const source = `#include <bits/stdc++.h>
int main() { auto end = std::chrono::steady_clock::now(); int ms; std::cin >> ms; end += std::chrono::milliseconds(ms);
  while (std::chrono::steady_clock::now() < end) {} std::cout << ${Math.random()}; }`;
    await compile(source, clangArgs(256, 'c++23')).result;
    const messages = vi.spyOn(Worker.prototype, 'postMessage');
    const all = results(await judge(request(source, cases(...times.split(' ').map((ms): [string, null] => [ms, null])))));
    const started = messages.mock.calls.filter(([message]) => 'letters' in message).length;
    messages.mockRestore();
    expect(all.map((r) => r.verdict)).toEqual(['RAN', 'RAN']);
    expect(started).toBe(runs);
  });

  it('reads and writes a million numbers about as fast as native code', async () => {
    const source = `#include <bits/stdc++.h>
int main() { std::ios::sync_with_stdio(false); std::cin.tie(nullptr); int n; std::cin >> n; long long s = 0;
  for (int i = 0; i < n; i++) { int x; std::cin >> x; s += x; std::cout << x << '\\n'; } std::cout << s << '\\n'; }`;
    const n = 500_000;
    const input = `${n}\n${Array.from({ length: n }, (_, i) => i - 250_000).join(' ')}\n`;
    const [result] = results(await judge(request(source, cases([input, null]), { timeLimitMs: 10_000 })));
    expect(result?.verdict).toBe('RAN');
    expect(result?.timeMs).toBeLessThan(1500);
  });

  describe('interactive problems', () => {
    const INTERACTOR = `#include <bits/stdc++.h>
using namespace std;
int main() {
    ifstream in("input.txt");
    int secret, limit;
    in >> secret >> limit;
    int queries = 0, x;
    string op;
    while (cin >> op >> x) {
        if (op == "?") {
            if (++queries > limit) { cerr << "wrong answer: more than " << limit << " queries"; return 1; }
            cout << (x < secret ? ">" : x > secret ? "<" : "=") << endl;
        } else {
            if (x == secret) { cerr << "ok, found " << x << " in " << queries << " queries"; return 0; }
            cerr << "wrong answer: " << x << " is not " << secret;
            return 1;
        }
    }
    cerr << "wrong answer: no final answer";
    return 2;
}`;

    const guesser = (flush: string, setup = '') => `#include <bits/stdc++.h>
using namespace std;
int main() {
    ${setup}
    int lo = 1, hi = 1000;
    while (lo < hi) {
        int mid = (lo + hi) / 2;
        cout << "? " << mid << ${flush};
        string reply;
        cin >> reply;
        if (reply == "=") { lo = hi = mid; break; }
        if (reply == ">") lo = mid + 1; else hi = mid - 1;
    }
    cout << "! " << lo << ${flush};
}`;

    const interactive = (source: string, tests: TestCase[], files: Record<string, string> = { 'interactor.cpp': INTERACTOR }) =>
      request(source, tests, { checker: 'interactive', files });

    it('accepts a program the interactor accepts, and shows what the interactor said', async () => {
      const events = await judge(interactive(guesser('endl'), cases(['42 10', null], ['1000 10', null], ['1 10', null])));
      expect(results(events).map((r) => r.verdict)).toEqual(['AC', 'AC', 'AC']);
      expect(results(events)[0]?.checkMessage).toMatch(/^ok, found 42 in \d+ queries$/);
      expect(results(events)[0]?.stdout).toContain('! 42');
    });

    it('says when an accepted program was over the time limit', async () => {
      const wait = 'auto end = chrono::steady_clock::now() + chrono::milliseconds(300); while (chrono::steady_clock::now() < end);';
      const [result] = results(await judge({ ...interactive(guesser('endl', wait), cases(['42 10', null])), timeLimitMs: 200 }));
      expect(result).toMatchObject({ verdict: 'SLOW', checkMessage: expect.stringMatching(/^ok, found 42/) });
    });

    it('works with fast streams as long as the program flushes', async () => {
      const events = await judge(interactive(guesser("'\\n' << flush", 'ios::sync_with_stdio(false); cin.tie(nullptr);'), cases(['777 10', null])));
      expect(results(events).map((r) => r.verdict)).toEqual(['AC']);
    });

    it('gives Idleness limit exceeded when the program forgets to flush', async () => {
      const events = await judge(interactive(guesser("'\\n'", 'ios::sync_with_stdio(false); cin.tie(nullptr);'), cases(['42 10', null])));
      const [result] = results(events);
      expect(result?.verdict).toBe('ILE');
      expect(result?.reason).toMatch(/flush/);
      expect(result?.timeMs).toBeLessThan(2000);
    });

    it('gives Wrong answer with the interactor’s message when it rejects the answer', async () => {
      const events = await judge(interactive(guesser('endl'), cases(['42 3', null])));
      const [result] = results(events);
      expect(result?.verdict).toBe('WA');
      expect(result?.checkMessage).toBe('wrong answer: more than 3 queries');
    });

    it('reports the program’s own runtime error, however soon the interactor ends after it', async () => {
      const often = cases(...Array.from({ length: LIMITS.maxCases }, (): [string, null] => ['42 10', null]));
      const events = await judge(interactive('#include <bits/stdc++.h>\nint main() { std::cout << "? 1" << std::endl; std::abort(); }', often));
      expect(results(events).map((r) => r.verdict)).toEqual(often.map(() => 'RE'));
    });

    it('keeps the interactor’s rejection, however soon the program crashes after it', async () => {
      const often = cases(...Array.from({ length: LIMITS.maxCases }, (): [string, null] => ['42 1', null]));
      const asksOn = '#include <bits/stdc++.h>\nint main() { for (std::string s;;) { std::cout << "? 1" << std::endl; if (!(std::cin >> s)) std::abort(); } }';
      const events = await judge(interactive(asksOn, often));
      expect(results(events).map((r) => [r.verdict, r.checkMessage])).toEqual(often.map(() => ['WA', 'wrong answer: more than 1 queries']));
    });

    const said = (result: CaseResult | undefined) => result?.transcript?.turns.map(({ from, text }) => `${from} ${text}`);

    it('keeps what both programs printed, in order', async () => {
      const [found, missed] = results(await judge(interactive(guesser('endl'), cases(['250 10', null], ['42 1', null]))));
      expect(found?.verdict).toBe('AC');
      expect(said(found)).toEqual(['program ? 500\n', 'interactor <\n', 'program ? 250\n', 'interactor =\n', 'program ! 250\n']);
      expect(missed?.verdict).toBe('WA');
      expect(said(missed)?.slice(0, 3)).toEqual(['program ? 500\n', 'interactor <\n', expect.stringContaining('program ? 250\n')]);
    });

    it('keeps it for a program that had to be stopped, and shows what never left it', async () => {
      const loops = '#include <bits/stdc++.h>\nint main() { std::string s; std::cout << "? 1" << std::endl; std::cin >> s; std::cout << "? 2\\n"; for (volatile int i = 0;; i++); }';
      const [endless] = results(await judge({ ...interactive(loops, cases(['42 10', null])), timeLimitMs: 100 }));
      expect(endless?.verdict).toBe('TLE');
      expect(said(endless)).toEqual(['program ? 1\n', 'interactor >\n']);
      const often = cases(...Array.from({ length: 10 }, (): [string, null] => ['42 10', null]));
      const idle = results(await judge(interactive(guesser("'\\n'", 'ios::sync_with_stdio(false); cin.tie(nullptr);'), often)));
      expect(idle.map((r) => [r.verdict, r.transcript])).toEqual(often.map(() => ['ILE', { turns: [], earlier: 0 }]));
    });

    it('says a run stopped while the interactor compiles was stopped', async () => {
      const files = { 'interactor.cpp': `${INTERACTOR}\nint unusedHere;\n` };
      const events = await judge(interactive(guesser('endl'), cases(['42 10', null]), files), (event, cancel) => {
        if (event.type === 'compiled') setTimeout(cancel, 50);
      });
      expect(results(events).map((r) => r.verdict)).toEqual(['SKIP']);
      expect(events.at(-1)).toMatchObject({ type: 'finished', summary: { verdict: 'SKIP' } });
    });

    it('stops with a clear message when there is no interactor', async () => {
      const events = await judge(interactive(guesser('endl'), cases(['42 10', null]), {}));
      expect(events.at(-1)).toMatchObject({ type: 'failed', message: expect.stringContaining('interactor.cpp') });
    });
  });

  describe('a checker', () => {
    const PAIR = `#include "testlib.h"
int main(int argc, char* argv[]) {
    registerTestlibCmd(argc, argv);
    int n = inf.readInt();
    int a = ouf.readInt(1, n, "a"), b = ouf.readInt(1, n, "b");
    ans.readInt();
    if (a == 13) quitf(_fail, "the jury has no such answer");
    if (a == 12) quitf(_pc(16), "%d of the way", a);
    if (a + b != n) quitf(_wa, "%d + %d is not %d", a, b, n);
    quitf(_ok, "%d + %d = %d", a, b, n);
}`;

    const ECHO = '#include <bits/stdc++.h>\nint main() { int n; std::string s; std::cin >> n >> std::ws; std::getline(std::cin, s); std::cout << s; }';

    const checked = (source: string, tests: TestCase[], checker = PAIR, patch: Partial<Request> = {}) =>
      request(source, tests, { checker: 'custom', files: { 'checker.cpp': checker }, ...patch });

    it('with testlib.h accepts any right answer, and says why it rejects others', async () => {
      const events = await judge(checked(ECHO, cases(['5 2 3', '1'], ['5 1 4', '1'], ['5 2 2', '1'], ['5 9 9', '1'], ['5 2 x', '1'], ['5 2', '1'])));
      const all = results(events);
      expect(all.map((r) => r.verdict)).toEqual(['AC', 'AC', 'WA', 'WA', 'WA', 'WA']);
      expect(all[0]?.checkMessage).toBe('ok 2 + 3 = 5');
      expect(all[2]).toMatchObject({ checkMessage: 'wrong answer 2 + 2 is not 5', diff: null, reason: 'the checker rejected the answer (exit code 1)', stdout: '2 2' });
      expect(all[3]?.checkMessage).toMatch(/violates the range/);
      expect(all[4]?.checkMessage).toMatch(/Expected integer, but "x" found/);
      expect(all[5]?.checkMessage).toMatch(/Unexpected end of file/);
      expect(summary(events)).toMatchObject({ summary: { verdict: 'WA', passed: 2, total: 6, firstFailed: 'c2' } });
    });

    it('can give part of the points, or say that it failed itself', async () => {
      const [partial, failed, needsAnswer] = results(await judge(checked(ECHO, cases(['20 12 1', '1'], ['20 13 1', '1'], ['5 2 3', null]))));
      expect(partial).toMatchObject({ verdict: 'WA', reason: 'the checker gave the answer only a part of the points (exit code 66)', checkMessage: 'partially correct (16) 12 of the way' });
      expect(failed).toMatchObject({ verdict: 'IE', reason: 'the checker exited with code 3', checkMessage: 'FAIL the jury has no such answer' });
      expect(needsAnswer).toMatchObject({ verdict: 'IE', checkMessage: expect.stringContaining('Unexpected end of file') });
    });

    it('can be plain C++, sees the whole output, and needs no expected output', async () => {
      const plain = `#include <bits/stdc++.h>
int main(int argc, char** argv) {
    std::ifstream in(argv[1]), out(argv[2]), answer("answer.txt");
    long long n, x, count = 0, last = 0;
    in >> n;
    while (out >> x) { last = x; count++; }
    std::cout << count << " numbers, last " << last << ", answer " << (answer.peek() == EOF ? "empty" : "given");
    return count == n && last == n ? 0 : 1;
}`;
      const prints = '#include <cstdio>\nint main() { int n; std::scanf("%d", &n); for (int i = 1; i <= n; i++) std::printf("%d\\n", i); }';
      const [big] = results(await judge(checked(prints, cases(['1000000', null]), plain)));
      expect(big).toMatchObject({ verdict: 'AC', checkMessage: '1000000 numbers, last 1000000, answer empty', stdoutBytes: 6888896, stdoutTruncated: true });
    });

    it('isn’t asked about a program that crashed, and its own crash isn’t the program’s fault', async () => {
      const crashes = '#include <cstdlib>\nint main() { std::abort(); }';
      expect(results(await judge(checked(crashes, cases(['5', '1']))))[0]).toMatchObject({ verdict: 'RE', checkMessage: null });
      expect(results(await judge(checked(ECHO, cases(['5 2 3', '1']), crashes)))[0]).toMatchObject({ verdict: 'IE', reason: expect.stringMatching(/^the checker crashed/), crash: [{ file: 'checker.cpp', line: 2, exact: true }] });
    });

    it('is missed when it isn’t there or doesn’t compile', async () => {
      const missing = await judge(checked(ECHO, cases(['5 2 3', '1']), PAIR, { files: {} }));
      expect(missing.at(-1)).toEqual({ type: 'failed', message: expect.stringContaining('needs a file named checker.cpp') });
      const broken = await judge(checked(ECHO, cases(['5 2 3', '1']), 'int main() { return x; }'));
      expect(broken.at(-1)).toEqual({ type: 'failed', message: expect.stringMatching(/checker\.cpp did not compile: .*use of undeclared identifier 'x'/) });
    });

    it('stops with the run', async () => {
      const endless = 'int main() { volatile unsigned long long x = 0; for (;;) x++; }';
      const events = await judge(checked(ECHO, cases(['5 2 3', '1']), endless), (event, cancel) => {
        if (event.type === 'caseStarted') setTimeout(cancel, 1500);
      });
      expect(results(events)[0]).toMatchObject({ verdict: 'SKIP' });
    });

    it('shares testlib.h with interactors, which can write their own output.txt', async () => {
      const interactor = `#include "testlib.h"
int main(int argc, char* argv[]) {
    registerInteraction(argc, argv);
    int secret = inf.readInt();
    for (int turn = 1;; turn++) {
        int guess = ouf.readInt(1, 100);
        tout << guess << std::endl;
        if (guess == secret) { std::cout << "=" << std::endl; quitf(_ok, "found in %d turns, answer %d", turn, ans.readInt()); }
        if (turn == 7) quitf(_wa, "too many turns");
        std::cout << (guess < secret ? ">" : "<") << std::endl;
    }
}`;
      const guess = (step: string) => `#include <bits/stdc++.h>
int main() { int lo = 1, hi = 100; for (;;) { int mid = ${step}; std::cout << mid << std::endl; char c; std::cin >> c; if (c == '=') return 0; (c == '>' ? lo : hi) = mid + (c == '>' ? 1 : -1); } }`;
      const play = async (step: string) => results(await judge(request(guess(step), cases(['37', '7']), { checker: 'interactive', files: { 'interactor.cpp': interactor } })))[0];
      expect(await play('(lo + hi) / 2')).toMatchObject({ verdict: 'AC', checkMessage: expect.stringMatching(/^ok found in \d turns, answer 7$/) });
      expect(await play('lo')).toMatchObject({ verdict: 'WA', checkMessage: 'wrong answer too many turns' });
    });
  });
});
