import { describe, expect, it } from 'vitest';
import { clangArgs } from './toolchain';
import { compileFiles } from './toolchain.test-support';

const VLA_SOURCE = `#include <bits/stdc++.h>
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

describe('the Run button’s compile', () => {
  it('accepts variable-length arrays without a warning, as g++ does', async () => {
    const { log } = await compileFiles(VLA_SOURCE, [...clangArgs(256, 'c++23'), '-fsyntax-only', '-Wno-unused-command-line-argument', '-fno-color-diagnostics']);
    expect(log).toBe('');
    expect(clangArgs(256, 'c++23').indexOf('-Wno-vla-cxx-extension')).toBeGreaterThan(clangArgs(256, 'c++23').indexOf('-Wextra'));
  }, 120_000);
});
