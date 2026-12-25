import { createHash } from 'node:crypto';

const ATTEMPTS = 3;

export async function retry<T>(from: string, action: () => T | Promise<T>): Promise<T> {
  for (let attempt = 1; ; attempt++) {
    try {
      return await action();
    } catch (err) {
      if (attempt === ATTEMPTS) throw new Error(`could not download ${from}`, { cause: err });
      await new Promise((resolve) => setTimeout(resolve, 1000 * attempt));
    }
  }
}

export const download = (url: string, sha256: string) => retry(url, async () => {
  const res = await fetch(url);
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  const file = Buffer.from(await res.arrayBuffer());
  if (createHash('sha256').update(file).digest('hex') !== sha256) throw new Error('it is not the file this build expects');
  return file;
});
