import { describe, expect, it } from 'vitest';
import { buildProgram } from '../core/toolchain.test-support';
import { run } from './runner.test-support.js';

const build = (source) => buildProgram(source, 'c++23', 64);

const DEEP = `#include <bits/stdc++.h>
char *volatile sink;
int deep(int d) { char buf[65536]; sink = buf; buf[0] = (char)d; if (d == 0) return 1; int r = deep(d - 1); buf[1] = (char)r; return buf[1] + 1; }
int main() { int n; std::cin >> n; std::cout << deep(n) << "\\n"; }`;
const LOCAL = `#include <bits/stdc++.h>
int main() { int n; std::cin >> n; volatile int a[MB_INTS]; for (int i = 0; i < MB_INTS; i += 4096) a[i] = i; std::cout << a[n] << "\\n"; }`;
const NULL = `#include <bits/stdc++.h>
using namespace std;
struct Node { int value; Node* next; int more[10000]; };
int main() {
  Node* volatile none = nullptr;
  void* volatile nowhere = nullptr;
  int kind, n;
  cin >> kind >> n;
  if (kind == 0) cout << none->value;
  if (kind == 1) none->value = n;
  if (kind == 2) cout << none->more[n + 9000];
  if (kind == 3) { Node last{1, nullptr, {}}; Node* volatile at = &last; for (int i = 0; i < n; i++) at = at->next; cout << at->value; }
  if (kind == 4) cout << strlen((const char*)nowhere);
  if (kind == 5) memcpy(nowhere, &n, sizeof n);
  if (kind == 6) memset(nowhere, n, n * 1000);
  if (kind == 7) { Node node{n, nullptr, {}}; swap(node, *none); cout << node.value; }
  if (kind == 8) { vector<int> empty(n - 2); cout << empty[n]; }
  if (kind == 9) { const string& text = *(string*)nowhere; cout << text; }
  if (kind == 10) {
    memcpy(nowhere, none, 0);
    vector<int> empty(n - 2);
    sort(&empty[0], &empty[0] + empty.size());
    vector<vector<long long>> rows(300, vector<long long>(n * 1000, 7));
    static int table[1 << 20];
    iota(begin(table), end(table), 0);
    string text(5'000'000, 'x');
    cout << accumulate(rows[299].begin(), rows[299].end(), 0LL) + table[n] + count(text.begin(), text.end(), 'x');
  }
}`;

describe('what a native program gets from the system', () => {
  it('turns stack overflow into a trap of its own and leaves normal runs alone', async () => {
    const program = await build(DEEP);
    expect(await run(program, '300\n')).toMatchObject({ stdout: '45\n', trap: null });
    expect((await run(program, '2000\n')).trap.kind).toBe('STACK_OVERFLOW');
    const unprotected = await WebAssembly.compile(program);
    expect((await run(program, '2000\n', {}, unprotected)).trap.kind).toBe('SIGSEGV');
  }, 120_000);

  it('handles a large local array in main', async () => {
    const [fits, tooBig] = await Promise.all(['10000000', '20000000'].map((ints) => build(LOCAL.replaceAll('MB_INTS', ints))));
    expect(await run(fits, '8192\n')).toMatchObject({ stdout: '8192\n', trap: null });
    expect((await run(tooBig, '8192\n')).trap.kind).toBe('STACK_OVERFLOW');
  }, 120_000);

  it('has nothing at address 0, so a null pointer crashes, and everything else is where it was', async () => {
    const program = await build(NULL);
    const { module, ...fine } = await run(program, '10 2');
    expect(fine).toMatchObject({ trap: null, exit: 0, stdout: '5014002' });
    for (let kind = 0; kind < 10; kind++) expect([kind, (await run(program, `${kind} 2`, {}, module)).trap?.kind]).toEqual([kind, 'SIGSEGV']);
    expect(await run(program, '1 2', {}, await WebAssembly.compile(program))).toMatchObject({ trap: null, exit: 0 });
  }, 120_000);
});
