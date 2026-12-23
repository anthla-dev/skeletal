import { describe, expect, it } from 'vitest';
import { lastBytes } from './last-bytes';

const bytes = (text: string) => new TextEncoder().encode(text);
const text = (data: Uint8Array) => new TextDecoder().decode(data);

describe('lastBytes', () => {
  it('gives back everything while it fits', () => {
    const kept = lastBytes(8);
    expect(text(kept.read())).toBe('');
    kept.push(bytes('abc'));
    kept.push(bytes('defgh'));
    expect(text(kept.read())).toBe('abcdefgh');
  });

  it('keeps only the end once there is more, whatever the size of each write', () => {
    for (const step of [1, 2, 3, 5, 7, 8, 9, 20]) {
      const kept = lastBytes(8);
      const all = Array.from({ length: 60 }, (_, i) => String.fromCharCode(97 + (i % 26))).join('');
      for (let i = 0; i < all.length; i += step) kept.push(bytes(all.slice(i, i + step)));
      expect(text(kept.read())).toBe(all.slice(-8));
    }
  });

  it('takes one write far bigger than it can hold', () => {
    const kept = lastBytes(4);
    kept.push(bytes('xy'));
    kept.push(bytes(`${'-'.repeat(1_000_000)}done`));
    expect(text(kept.read())).toBe('done');
  });
});
