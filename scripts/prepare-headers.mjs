import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { gzipSync } from 'node:zlib';

const clang = JSON.parse(readFileSync(join('node_modules', '@yowasp', 'clang', 'package.json'), 'utf8')).version;
const out = join('public', 'clang', clang);
const ATTEMPTS = 3;

const WITHOUT_EXCEPTIONS = [
  [
    /try \{\n\s+result = std::stoll\(buffer\);\n\s+\} catch \(const std::exception&\) \{\n\s+(in\.quit\([^\n]+\);)\n\s+\} catch \(\.\.\.\) \{\n[^\n]+\n\s+\}/,
    'errno = 0;\n    result = std::strtoll(buffer, nullptr, 10);\n    if (errno == ERANGE)\n        $1',
  ],
  [
    /try \{\n\s+result = std::stoull\(buffer\);\n\s+\} catch \(const std::exception&\) \{\n\s+(in\.quit\([^\n]+\);)\n\s+\} catch \(\.\.\.\) \{\n[^\n]+\n\s+\}/,
    'errno = 0;\n    result = std::strtoull(buffer, nullptr, 10);\n    if (errno == ERANGE)\n        $1',
  ],
  [/throw "Unexpected verdict";/, 'std::abort();'],
];

const PARTIAL_POINTS = [/#ifndef PC_BASE_EXIT_CODE\n/, '#define PC_BASE_EXIT_CODE 50\n$&'];

const HEADERS = {
  'testlib.h': {
    url: 'https://raw.githubusercontent.com/MikeMirzayanov/testlib/4f3df1d02ff0d5c8c29195b3c7dbec6db45118df/testlib.h',
    sha256: '70683174e7e4d99a5ee46d47aa4fa2d12fc85631443181a12a2e5023152397f0',
    edits: [...WITHOUT_EXCEPTIONS, PARTIAL_POINTS],
  },
};

const sha256 = (data) => createHash('sha256').update(data).digest('hex');

async function download(url) {
  for (let attempt = 1; ; attempt++) {
    try {
      const res = await fetch(url);
      if (!res.ok) throw new Error(`HTTP ${res.status}`);
      return Buffer.from(await res.arrayBuffer());
    } catch (err) {
      if (attempt === ATTEMPTS) throw new Error(`could not download ${url}`, { cause: err });
      await new Promise((resolve) => setTimeout(resolve, 1000 * attempt));
    }
  }
}

mkdirSync(out, { recursive: true });
const files = {};
for (const [name, { url, sha256: expected, edits }] of Object.entries(HEADERS)) {
  const [base, extension] = name.split('.');
  files[name] = `${base}-${sha256(JSON.stringify([expected, edits.map(([from, to]) => [String(from), to])])).slice(0, 16)}.${extension}`;
  const target = join(out, `${files[name]}.bin`);
  if (!existsSync(target)) {
    const original = await download(url);
    if (sha256(original) !== expected) throw new Error(`${url} is not the file this build expects`);
    let text = original.toString('utf8');
    for (const [from, to] of edits) {
      if (!from.test(text)) throw new Error(`${name} has nothing that matches ${from}`);
      text = text.replace(from, to);
    }
    writeFileSync(`${target}.tmp`, gzipSync(text, { level: 9 }));
    renameSync(`${target}.tmp`, target);
  }
  for (const old of readdirSync(out)) if (old.startsWith(`${base}-`) && old !== `${files[name]}.bin`) rmSync(join(out, old));
}
writeFileSync(join(out, 'headers.json'), JSON.stringify(files));
console.log(`headers ready in ${out}: ${Object.keys(files).join(', ')}`);
