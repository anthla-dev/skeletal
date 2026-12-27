import { describe, expect, it } from 'vitest';
import { CodeHelp } from '../engine/page.js';
import { problem } from './runs.test-support.js';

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

function start(source) {
  const states = [];
  const found = [];
  const help = new CodeHelp(problem(source), ({ intelligence, diagnostics }) => {
    if (intelligence) states.push(intelligence);
    else found.push(diagnostics);
  });
  help.follow(true, true);
  const errors = () => found.at(-1)?.filter(({ severity }) => severity === 'error').map(({ line, message }) => `${line}: ${message}`);
  return {
    help,
    states,
    errors: () => expect.poll(errors, { timeout: 60_000, interval: 100 }),
    edit(changed, patch) {
      found.length = 0;
      help.edited(problem(changed, patch));
    },
  };
}

describe('clangd, the real one, in this browser', () => {
  it('reports problems, completes, explains, and finds definitions', async () => {
    const { help, states, errors, edit } = start(SOURCE);
    await errors().toEqual([expect.stringMatching(/^7: /)]);
    expect(states).toEqual([{ state: 'loading' }, { state: 'ready' }]);

    edit(SOURCE.replace('int y = ;', 'int y = 1; v.'));
    await errors().toEqual([expect.stringMatching(/^8: .*'cout'/)]);
    const members = await help.completion(7, 18, '.');
    expect(members.items.map((i) => i.textEdit?.newText ?? i.insertText ?? i.label)).toEqual(expect.arrayContaining([expect.stringMatching(/^push_back/)]));
    expect((await help.hover(6, 6)).contents.value).toMatch(/sort/);
    expect((await help.signatureHelp(8, 19)).signatures[0]?.label).toMatch(/twice\(int x\)/);
    expect((await help.definition(8, 15))[0]?.range.start.line).toBe(2);

    edit(SOURCE.replace('int y = ;', 'int y = bitset<9>(4)._Find_first(); try { throw y; } catch (int x) { y = x; }'), { std: 'c++20' });
    await errors().toEqual([]);
    edit(`#include <ext/pb_ds/assoc_container.hpp>\n${SOURCE.replace('int y = ;', '__gnu_pbds::gp_hash_table<int, int> h; int y = h[1];')}`, { std: 'c++20' });
    await errors().toEqual([]);

    help.follow(false, true);
    expect(states.at(-1)).toEqual({ state: 'off' });
    expect(await help.hover(1, 1)).toBeNull();
    help.free();
  }, 180_000);

  it('reads the files that main.cpp includes, and follows changes in them', async () => {
    const source = '#include "lib.h"\nint main() { return twice(2); }\n';
    const { help, errors, edit } = start(source);
    await errors().toEqual(expect.arrayContaining([expect.stringMatching(/'lib\.h' file not found/)]));

    const files = { 'lib.h': '#include "deep.h"\n', 'deep.h': 'inline int twice(int x) { return 2 * x; }\n' };
    edit(source, { files });
    await errors().toEqual([]);
    edit(`${source}\n`, { files: { ...files, 'deep.h': 'inline int thrice(int x) { return 3 * x; }\n' } });
    await errors().toEqual([expect.stringMatching(/undeclared identifier 'twice'/)]);
    edit(source, { files: { 'lib.h': '#include "deep.h"\n' } });
    await errors().toEqual(expect.arrayContaining([expect.stringMatching(/'deep\.h' file not found/)]));
    help.free();
  }, 240_000);
});
