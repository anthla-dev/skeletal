import { execFileSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readFileSync, readdirSync, renameSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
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

const GCC = 'https://github.com/gcc-mirror/gcc.git';
const GCC_14_2 = '04696df09633baf97cdbbdd6e9929b9d472161d3';
const PB_DS = 'libstdc++-v3/include/ext';
const LICENSES = ['COPYING3', 'COPYING.RUNTIME'];
const STAND_INS = join('scripts', 'pb_ds');

const sha256 = (data) => createHash('sha256').update(data).digest('hex');

function readFolder(folder) {
  return Object.fromEntries(readdirSync(folder, { withFileTypes: true }).map((entry) => {
    const path = join(folder, entry.name);
    return [entry.name, entry.isDirectory() ? readFolder(path) : readFileSync(path, 'utf8')];
  }));
}

async function retry(what, action) {
  for (let attempt = 1; ; attempt++) {
    try {
      return await action();
    } catch (err) {
      if (attempt === ATTEMPTS) throw new Error(`could not download ${what}`, { cause: err });
      await new Promise((resolve) => setTimeout(resolve, 1000 * attempt));
    }
  }
}

const download = (url) => retry(url, async () => {
  const res = await fetch(url);
  if (!res.ok) throw new Error(`HTTP ${res.status}`);
  return Buffer.from(await res.arrayBuffer());
});

const downloadPbds = () => retry(GCC, () => {
  const folder = mkdtempSync(join(tmpdir(), 'pb_ds-'));
  const git = (...args) => execFileSync('git', ['-C', folder, '-c', 'core.autocrlf=false', '-c', 'gc.auto=0', ...args], { stdio: ['ignore', 'ignore', 'inherit'] });
  try {
    git('init', '--quiet');
    git('remote', 'add', 'origin', GCC);
    git('fetch', '--quiet', '--depth=1', '--filter=blob:none', 'origin', GCC_14_2);
    git('sparse-checkout', 'set', '--no-cone', `/${PB_DS}/pb_ds/`, `/${PB_DS}/typelist.h`, ...LICENSES.map((name) => `/${name}`));
    git('checkout', '--quiet', GCC_14_2);
    return { ext: readFolder(join(folder, PB_DS)), licenses: Object.fromEntries(LICENSES.map((name) => [name, readFileSync(join(folder, name), 'utf8')])) };
  } finally {
    rmSync(folder, { recursive: true, force: true });
  }
});

function save(target, text) {
  writeFileSync(`${target}.tmp`, gzipSync(text, { level: 9 }));
  renameSync(`${target}.tmp`, target);
}

const dropOlder = (base, name) => {
  for (const old of readdirSync(out)) if (old.startsWith(`${base}-`) && old !== `${name}.bin`) rmSync(join(out, old));
};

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
    save(target, text);
  }
  dropOlder(base, files[name]);
}

const standIns = readFolder(STAND_INS);
files.pb_ds = `pb_ds-${sha256(JSON.stringify([GCC_14_2, standIns])).slice(0, 16)}.json`;
const bundle = join(out, `${files.pb_ds}.bin`);
if (!existsSync(bundle)) {
  const { ext, licenses } = await downloadPbds();
  save(bundle, JSON.stringify({ ...standIns, ext: { ...ext, ...standIns.ext }, ...licenses }));
}
dropOlder('pb_ds', files.pb_ds);

writeFileSync(join(out, 'headers.json'), JSON.stringify(files));
console.log(`headers ready in ${out}: ${Object.keys(files).join(', ')}`);
