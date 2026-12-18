import { describe, expect, it } from 'vitest';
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

describe('clangd, the real one, in this browser', () => {
  it('reports problems, completes, explains, and finds definitions', async () => {
    const failures: string[] = [];
    const published: { version: number; diagnostics: LspDiagnostic[] }[] = [];
    const clangd = startClangd('c++23', SOURCE, {
      failed: (message) => failures.push(message),
      diagnostics: (version, diagnostics) => published.push({ version, diagnostics }),
    });
    try {
      await expect.poll(() => published.length, { timeout: 120_000, interval: 200 }).toBeGreaterThan(0);
      expect(failures).toEqual([]);
      expect(published[0]!.diagnostics.map((d) => [d.range.start.line, d.severity])).toEqual([[6, 1]]);

      clangd.change(SOURCE.replace('int y = ;', 'int y = 1; v.'));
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
      clangd.change(SOURCE.replace('int y = ;', 'int y = 2;'));
      await expect.poll(() => published.at(-1)!.version, { timeout: 60_000, interval: 100 }).toBe(clangd.version());
      expect(published.at(-1)!.diagnostics.filter((d) => d.severity === 1)).toEqual([]);
    } finally {
      clangd.stop();
    }
  }, 180_000);

  it('turns requests away once stopped', async () => {
    const clangd = startClangd('c++23', SOURCE, { failed: () => {}, diagnostics: () => {} });
    clangd.stop();
    await expect(clangd.hover(1, 1)).rejects.toThrow('clangd stopped');
  });
});
