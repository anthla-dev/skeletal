import { describe, expect, it, vi } from 'vitest';
import { runsExceptions, usesExceptions } from './exceptions';

describe('whether code uses exceptions', () => {
  it.each([
    'int main() { try { f(); } catch (...) {} }',
    'void f() { throw 1; }',
    'void f() throw();',
    'int x = 1\'000\'000; void f() { throw x; }',
    'char c = \'"\'; void f() { throw c; }',
    '// a comment\nvoid f() { throw 1; } // try',
    'auto s = R"x(a " b)x"; void f() { throw s; }',
    'switch (c) { case\'a\': throw 1; }',
    'auto c = u8\'"\'; void f() { throw c; }',
    'int x = 0xFF\'FF; double y = 1\'0.5e-3; void f() { throw \'x\'; }',
  ])('sees it in %j', (source) => expect(usesExceptions(source, {})).toBe(true));

  it.each([
    'int main() {}',
    '// try all subsets, and catch mistakes',
    '/* throw\n   away */ int main() {}',
    '// one line \\\n try the next',
    'const char* s = "try again \\" throw";',
    'auto s = R"(catch)";',
    'auto s = R"x(a )" try )x";',
    'int try_count, retry, catcher, throws;',
    '/* never closed: try',
  ])('sees none in %j', (source) => expect(usesExceptions(source, {})).toBe(false));

  it('asks the browser whether it can run them, with a module that is in order otherwise', () => {
    const asked = vi.spyOn(WebAssembly, 'validate').mockReturnValue(false);
    expect(runsExceptions()).toBe(false);
    const [module] = asked.mock.calls[0]!;
    asked.mockRestore();
    const plain = new Uint8Array(module as Uint8Array);
    plain[plain.lastIndexOf(0x69)] = 0x7f;
    expect(WebAssembly.validate(plain)).toBe(true);
  });

  it('looks into the files that the code includes', () => {
    expect(usesExceptions('#include "lib.h"', { 'lib.h': 'void f() { throw 1; }' })).toBe(true);
    expect(usesExceptions('#include "lib.h"', { 'lib.h': '// try' })).toBe(false);
  });
});
