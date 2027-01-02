import { describe, expect, it } from 'vitest';
import { build, buildProgram, check, needsRest } from './builder.test-support.js';
import { run } from './runner.test-support.js';

const VARIABLE_LENGTH_ARRAYS = `#include <bits/stdc++.h>
using namespace std;
int main() {
  int n;
  cin >> n;
  int a[n];
  vector<int> adj[n];
  for (int i = 0; i < n; i++) { cin >> a[i]; adj[i].push_back(a[i]); }
  cout << adj[n - 1].size() << '\\n';
}
`;

const COMMENTS = `// one
#include <bits/stdc++.h>
/* two */
/** three */
int main() { std::cout << 1; /// four
}
`;

const COROUTINE = `#include <bits/stdc++.h>
struct Count {
  struct promise_type {
    int value;
    Count get_return_object() { return {std::coroutine_handle<promise_type>::from_promise(*this)}; }
    std::suspend_always initial_suspend() noexcept { return {}; }
    std::suspend_always final_suspend() noexcept { return {}; }
    std::suspend_always yield_value(int given) { value = given; return {}; }
    void return_void() {}
    void unhandled_exception() {}
  };
  std::coroutine_handle<promise_type> at;
};
Count to(int n) { for (int i = 1; i <= n; i++) co_yield i; }
int main() {
  Count count = to(3);
  for (count.at.resume(); !count.at.done(); count.at.resume()) std::cout << count.at.promise().value;
}
`;

const printed = async (source, program) => (await run(buildProgram(source, program), '')).stdout;

describe('a program', () => {
  it('needs the rest of Clang only if it has something that few programs have', async () => {
    expect([VARIABLE_LENGTH_ARRAYS, COMMENTS, COROUTINE].map(needsRest)).toEqual([false, false, true]);
    expect(await printed(COROUTINE)).toBe('123');
  });

  it('may have variable-length arrays without a warning, as with g++', () => {
    expect(check(VARIABLE_LENGTH_ARRAYS)).toEqual({ ok: true, log: '', reason: null, made: null });
  });

  it.each(['c++20', 'c++23'])('of %s does the same with a precompiled header as without', async (std) => {
    const rest = '#include <bits/stdc++.h>\nint main() { std::map<int, long> m{{1, __cplusplus}}; std::cout << m[1]; }\n';
    for (const throws of ['', 'void f() { throw 1; }\n']) {
      const [fast, slow] = await Promise.all(['', 'int first;\n'].map((first) => printed(`${first}${rest}${throws}`, { std })));
      expect(fast).toMatch(/^20\d{4}$/);
      expect(slow).toBe(fast);
    }
  });

  it('can’t be broken by files with the names of ours, and gets its own testlib.h', async () => {
    const names = ['usr', 'tmp', 'include', 'main.o', 'main.wasm', 'fast-io.o', 'libc++.a', 'commands.json', 'stdc++.h', 'vector'];
    const files = { ...Object.fromEntries(names.map((name) => [name, '#error not this one\n'])), 'testlib.h': '#define ANSWER 42\n' };
    expect(await printed('#include <bits/stdc++.h>\n#include "testlib.h"\nint main() { std::cout << ANSWER; }\n', { files })).toBe('42');
  });

  it('has the bitset searches of GCC, and its trees', async () => {
    const source = `#include <bits/stdc++.h>
#include <ext/pb_ds/assoc_container.hpp>
using namespace __gnu_pbds;
int main() {
  std::bitset<100> b;
  b[70] = 1;
  tree<int, null_type, std::less<int>, rb_tree_tag, tree_order_statistics_node_update> t;
  t.insert(5); t.insert(9);
  std::cout << b._Find_first() << ' ' << t.order_of_key(9);
}
`;
    expect(await printed(source)).toBe('70 1');
  });

  it('is told about its mistakes with their places', () => {
    const { ok, log, reason, made } = build('#include "a.h"\nint main() { return x; }\n', { files: { 'a.h': 'int y = z;\n' } });
    expect({ ok, reason, made }).toEqual({ ok: false, reason: null, made: null });
    expect(log.split('\n').filter((line) => line.includes('error:'))).toEqual([
      "./a.h:1:9: error: use of undeclared identifier 'z'",
      "main.cpp:2:21: error: use of undeclared identifier 'x'",
    ]);
  });
});
