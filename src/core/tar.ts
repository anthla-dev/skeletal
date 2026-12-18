export function readTar(tar: Uint8Array, keep: (name: string) => boolean): [string, Uint8Array][] {
  const decoder = new TextDecoder();
  const files: [string, Uint8Array][] = [];
  for (let at = 0; at + 512 <= tar.length && tar[at] !== 0;) {
    const field = (from: number, to: number) => decoder.decode(tar.subarray(at + from, at + to)).replace(/\0[\s\S]*$/, '');
    const size = parseInt(field(124, 136).trim(), 8) || 0;
    const name = [field(345, 500), field(0, 100)].filter(Boolean).join('/');
    const type = tar[at + 156];
    if ((type === 0x30 || type === 0) && keep(name)) files.push([name, tar.subarray(at + 512, at + 512 + size)]);
    at += 512 + Math.ceil(size / 512) * 512;
  }
  return files;
}
