import { expect, it, vi } from 'vitest';
import { runsExceptions } from './exceptions';

it('asks the browser whether it can run exceptions, with a module that is in order otherwise', () => {
  const asked = vi.spyOn(WebAssembly, 'validate').mockReturnValue(false);
  expect(runsExceptions()).toBe(false);
  const [module] = asked.mock.calls[0]!;
  asked.mockRestore();
  const plain = new Uint8Array(module as Uint8Array);
  plain[plain.lastIndexOf(0x69)] = 0x7f;
  expect(WebAssembly.validate(plain)).toBe(true);
});
