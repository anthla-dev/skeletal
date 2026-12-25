import { describe, expect, it } from 'vitest';
import type { Code } from '../core/includes';
import type { LspDiagnostic } from '../core/lsp';
import { startClangd } from './clangd';

const SOURCE = `#include <bits/stdc++.h>
using namespace std;
int twice(int x) { return 2 * x; }
int main() {
    vector<int> v = {3, 1, 2};
    sort(v.begin(), v.end());
    int y = ;
    cout << twice(v.size()) << '\\n';
}
`;

const code = (source: string, patch: Partial<Code> = {}): Code => ({ source, std: 'c++23', files: {}, ...patch });

describe('clangd, the real one, in this browser', () => {
  it('reports problems, completes, explains, and finds definitions', async () => {
    const failures: string[] = [];
    const published: { version: number; diagnostics: LspDiagnostic[] }[] = [];
    const clangd = startClangd(code(SOURCE), {
      failed: (message) => failures.push(message),
      diagnostics: (version, diagnostics) => published.push({ version, diagnostics }),
    });
    try {
      await expect.poll(() => published.length, { timeout: 120_000, interval: 200 }).toBeGreaterThan(0);
      expect(failures).toEqual([]);
      expect(published[0]!.diagnostics.map((d) => [d.range.start.line, d.severity])).toEqual([[6, 1]]);

      clangd.change(code(SOURCE.replace('int y = ;', 'int y = 1; v.')));
      await expect.poll(() => published.at(-1)!.version, { timeout: 60_000, interval: 100 }).toBe(clangd.version());

      const members = await clangd.completion(7, 18, '.') as { items: { label: string; insertText?: string; textEdit?: { newText: string } }[] };
      expect(members.items.map((i) => i.textEdit?.newText ?? i.insertText ?? i.label)).toEqual(expect.arrayContaining([expect.stringMatching(/^push_back/)]));

      const hover = await clangd.hover(6, 6) as { contents: { value: string } };
      expect(hover.contents.value).toMatch(/sort/);

      const help = await clangd.signatureHelp(8, 19) as { signatures: { label: string }[] };
      expect(help.signatures[0]?.label).toMatch(/twice\(int x\)/);

      const found = await clangd.definition(8, 15) as { uri: string; range: { start: { line: number } } }[];
      expect(found[0]?.range.start.line).toBe(2);

      clangd.standard('c++20');
      clangd.change(code(SOURCE.replace('int y = ;', 'int y = bitset<9>(4)._Find_first(); try { throw y; } catch (int x) { y = x; }')));
      await expect.poll(() => published.at(-1)!.version, { timeout: 60_000, interval: 100 }).toBe(clangd.version());
      expect(published.at(-1)!.diagnostics.filter((d) => d.severity === 1)).toEqual([]);

      clangd.change(code(`#include <ext/pb_ds/assoc_container.hpp>\n${SOURCE.replace('int y = ;', '__gnu_pbds::gp_hash_table<int, int> h; int y = h[1];')}`));
      await expect.poll(() => published.at(-1)!.version, { timeout: 60_000, interval: 100 }).toBe(clangd.version());
      expect(published.at(-1)!.diagnostics.filter((d) => d.severity === 1)).toEqual([]);
    } finally {
      clangd.stop();
    }
  }, 180_000);

  it('reads the files that main.cpp includes, and follows changes in them', async () => {
    const source = '#include "lib.h"\nint main() { return twice(2); }\n';
    const published: { version: number; errors: string[] }[] = [];
    const clangd = startClangd(code(source), {
      failed: (message) => published.push({ version: -1, errors: [message] }),
      diagnostics: (version, list) => published.push({ version, errors: list.filter((d) => d.severity === 1).map((d) => d.message) }),
    });
    const errors = () => expect.poll(() => (published.at(-1)?.version === clangd.version() ? published.at(-1)?.errors.join('; ') : null), { timeout: 60_000, interval: 100 });
    try {
      await expect.poll(() => published.length, { timeout: 120_000, interval: 200 }).toBeGreaterThan(0);
      expect(published[0]!.errors[0]).toMatch(/'lib\.h' file not found/);

      const right = { 'lib.h': '#include "deep.h"\n', 'deep.h': 'inline int twice(int x) { return 2 * x; }\n' };
      const before = clangd.version();
      clangd.change(code(source, { files: right }));
      await expect.poll(() => clangd.version(), { timeout: 10_000 }).toBe(before + 1);
      await errors().toBe('');

      clangd.change(code(`${source}\n`, { files: { ...right, 'deep.h': 'inline int thrice(int x) { return 3 * x; }\n' } }));
      await errors().toMatch(/undeclared identifier 'twice'/);

      clangd.change(code(source, { files: { 'lib.h': '#include "deep.h"\n' } }));
      await errors().toMatch(/'deep\.h' file not found/);
    } finally {
      clangd.stop();
    }
  }, 240_000);

  it('turns requests away once stopped', async () => {
    const clangd = startClangd(code(SOURCE), { failed: () => {}, diagnostics: () => {} });
    clangd.stop();
    await expect(clangd.hover(1, 1)).rejects.toThrow('clangd stopped');
  });
});
