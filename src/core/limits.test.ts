import { describe, expect, it } from 'vitest';
import { MB, judgedTimeMs, killAfterMs, maxMemoryBytes, programMemoryKb, stackMb } from './limits';

describe('limits', () => {
  it('gives the stack as much as the memory limit, up to the 256 MB of Codeforces', () => {
    expect([0, 1, 16, 100, 256, 1024].map(stackMb)).toEqual([1, 1, 16, 100, 256, 256]);
  });

  it('reserves the stack on top of the memory limit, within 4 GB', () => {
    expect(maxMemoryBytes(1024)).toBe(1280 * MB);
    expect(maxMemoryBytes(64)).toBe(128 * MB);
    expect(maxMemoryBytes(4090)).toBe(4096 * MB);
  });

  it('leaves the stack out of the memory a program is said to use', () => {
    expect(programMemoryKb(128 * MB, 64)).toBe(64 * 1024);
    expect(programMemoryKb(68 * MB + 1536, 64)).toBe(4 * 1024 + 1);
    expect(programMemoryKb(MB, 64)).toBe(0);
  });

  it('triples the time limit for WebAssembly and stops the program half a second after that', () => {
    expect(judgedTimeMs(1000)).toBe(3000);
    expect(judgedTimeMs(1234.4)).toBe(3703);
    expect(killAfterMs(1000)).toBe(3500);
  });
});
