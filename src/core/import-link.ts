import { problemUrl } from './codeforces';
import { isRecord } from './json';
import { cleanSample, readStatement, type Statement } from './statement';

export const IMPORT_HASH = '#import=';

export interface PageContents {
  url: string;
  text: string;
  samples: [string, string][];
}

function parse(hash: string): unknown {
  try {
    return JSON.parse(decodeURIComponent(hash.slice(IMPORT_HASH.length)));
  } catch {
    return null;
  }
}

export function readImportHash(hash: string): Statement | null {
  const page = parse(hash);
  if (!isRecord(page) || typeof page.text !== 'string') return null;
  const statement = readStatement(page.text);
  if (!statement) return null;
  const samples = (Array.isArray(page.samples) ? page.samples : [])
    .filter((pair): pair is [string, string] => Array.isArray(pair) && pair.length === 2 && pair.every((text) => typeof text === 'string'))
    .map(([input, expected]) => ({ input: cleanSample(input), expected: cleanSample(expected) }));
  return {
    ...statement,
    url: typeof page.url === 'string' ? problemUrl(page.url, statement.name) : null,
    samples: samples.length ? samples : statement.samples,
  };
}
