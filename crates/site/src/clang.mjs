import { readFileSync, readdirSync, writeFileSync, writeSync } from 'node:fs';
import { join } from 'node:path';
import { commands } from '@yowasp/clang';

const [folder, made, tool, ...args] = process.argv.slice(2);

const read = (path) => Object.fromEntries(readdirSync(path, { withFileTypes: true }).map((entry) => {
  const at = join(path, entry.name);
  return [entry.name, entry.isDirectory() ? read(at) : readFileSync(at)];
}));

const print = (bytes) => { if (bytes) writeSync(process.stderr.fd, bytes); };

const files = await commands[tool](args, read(folder), { stdout: print, stderr: print });
writeFileSync(join(folder, made), files[made]);
