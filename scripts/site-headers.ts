import { readFileSync } from 'node:fs';

export function siteHeaders(): Record<string, string> {
  const [everyPage = ''] = readFileSync('public/_headers', 'utf8').split('\n/clang/*');
  return Object.fromEntries([...everyPage.matchAll(/^\s+([\w-]+):\s*(.+)$/gm)].map(([, name = '', value = '']) => [name, value]));
}
