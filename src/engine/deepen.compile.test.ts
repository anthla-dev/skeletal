import { describe, expect, it } from 'vitest';
import { buildProgram as build } from '../core/toolchain.test-support';
import { setupFor } from '../workers/program.test-support';
import { checkStack, deepen } from './code';
import { ENTER, HOPS } from './contract';
import { attach, endProgram, openProgram, programStdout, systemCalls } from './program';

type Call = (...args: unknown[]) => unknown;

async function run(wasm: Uint8Array, input: string) {
  let hops = 0;
  const module = await WebAssembly.compile(wasm as BufferSource);
  const deep = Object.fromEntries(WebAssembly.Module.imports(module).filter((i) => i.module === HOPS).map(({ name }) => [name, (...args: unknown[]) => {
    hops++;
    return (instance.exports[`${ENTER}${name}`] as Call)(...args);
  }]));
  openProgram(setupFor(input));
  const instance = await WebAssembly.instantiate(module, { wasi_snapshot_preview1: systemCalls(), [HOPS]: deep });
  attach(instance.exports.memory as WebAssembly.Memory);
  expect(instance.exports._start).toThrow('unreachable');
  const { exit, trap } = endProgram({ message: 'unreachable', overflowed: false, exception: false });
  return { stdout: new TextDecoder().decode(programStdout()), exit, trap, hops, entries: Object.keys(deep).length };
}

const EVERY_KIND = `#include <bits/stdc++.h>
using namespace std;
struct Node { virtual ~Node() = default; virtual double value(int depth) const = 0; };
struct Leaf : Node { double value(int depth) const override { return depth * 0.5; } };
struct Inner : Node {
  unique_ptr<Node> child;
  double value(int depth) const override { return child->value(depth + 1) + 1; }
};
int odd(int n);
int even(int n) { return n == 0 ? 1 : odd(n - 1) + 1; }
int odd(int n) { return n == 0 ? 0 : even(n - 1) + 2; }
long long wide(long long a, float b, double c, unsigned d, short e, bool f, char g, long long h) {
  if (d == 0) return a + (long long)b + (long long)c + e + f + g + h;
  long long below = wide(a * 3 + 1, b + 1, c * 0.5 + d, d - 1, e + 1, !f, g ^ 1, h - a);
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
  cout << down(n) << ' ' << self(self, n) << ' ' << even(n) << ' ' << odd(n) << ' ' << wide(7, 0.25f, 1e6, n, -3, true, 'x', 1LL << 60) << ' '
       << tree->value(0) << ' ' << accumulate(seen.begin(), seen.end(), 0LL) << endl;
  return 3;
}`;

describe('deep recursion', () => {
  it('leaves a module alone when nothing in it can recurse, or when it can’t be read', () => {
    expect(deepen(new Uint8Array([1, 2, 3]))).toBeNull();
    expect(deepen(new Uint8Array([0, 0x61, 0x73, 0x6d, 1, 0, 0, 0]))).toBeNull();
  });

  it('runs every kind of recursion the same when it continues on another stack', async () => {
    const plain = checkStack(await build(EVERY_KIND))!;
    const few = await run(plain, '300\n');
    const deep = deepen(plain, 4000)!;
    const same = await run(deep, '300\n');
    expect({ stdout: same.stdout, exit: same.exit, trap: same.trap }).toEqual({ stdout: few.stdout, exit: 3, trap: null });
    expect(same.hops).toBeGreaterThan(50);
    expect(few.hops).toBe(0);
  }, 120_000);
});
