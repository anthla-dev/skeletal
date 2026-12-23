export function splitKeys(data: string): string[] {
  const keys: string[] = [];
  let i = 0;
  while (i < data.length) {
    if (data[i] === '\x1b' && i + 1 < data.length) {
      if (data[i + 1] === '[') {
        let j = i + 2;
        while (j < data.length && !(data.charCodeAt(j) >= 0x40 && data.charCodeAt(j) <= 0x7e)) j++;
        keys.push(data.slice(i, j + 1));
        i = j + 1;
      } else if (data[i + 1] === 'O') {
        keys.push(data.slice(i, i + 3));
        i += 3;
      } else {
        keys.push(data.slice(i, i + 2));
        i += 2;
      }
      continue;
    }
    let j = i;
    while (j < data.length) {
      const c = data.charCodeAt(j);
      if (c < 0x20 || c === 0x7f) break;
      j++;
    }
    if (j > i) {
      keys.push(data.slice(i, j));
      i = j;
      continue;
    }
    keys.push(data.charAt(i));
    i += 1;
  }
  return keys;
}

export const printable = (k: string) => !k.startsWith('\x1b') && k >= ' ' && k !== '\x7f';
