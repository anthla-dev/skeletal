import { describe, expect, it } from 'vitest';
import { IMPORT_HASH, readImportHash } from './import-link';

const TEXT = 'D1. Easy\ntime limit per test\n1 second\nmemory limit per test\n64 megabytes\nExample\nInput\n1 2\nOutput\n3\n';

const link = (page: unknown) => IMPORT_HASH + encodeURIComponent(typeof page === 'string' ? page : JSON.stringify(page));

describe('a link that brings a problem', () => {
  it('gives the statement, with the exact samples of the page', () => {
    const samples = [['1  2\n\n3\n', '6\n'], ['4', '']];
    const read = readImportHash(link({ text: TEXT, samples }));
    expect(read).toMatchObject({ name: 'D1. Easy', timeLimitMs: 1000, samples: [{ input: '1  2\n\n3', expected: '6' }, { input: '4', expected: '' }] });
    expect(readImportHash(link({ url: 'https://codeforces.com/contest/7/problem/D1', text: TEXT, samples }))).toEqual(read);
  });

  it('can come from anyone, so it is checked', () => {
    for (const page of ['', '{', 'null', '[]', '{"text":5}', { text: 'nothing here' }]) expect(readImportHash(link(page))).toBeNull();
    expect(readImportHash(`${IMPORT_HASH}%E0%A4%A`)).toBeNull();
    const odd = readImportHash(link({ url: 'javascript:alert(1)', text: TEXT, samples: [['1'], [1, 2], 'x', null, ['8', '9', '10']], source: 'int main() {}', files: { a: 'b' } }));
    expect(odd).toMatchObject({ samples: [{ input: '1 2', expected: '3' }] });
    for (const key of ['url', 'source', 'files']) expect(Object.keys(odd!)).not.toContain(key);
  });
});
