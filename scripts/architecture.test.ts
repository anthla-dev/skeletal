import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseSync } from 'oxc-parser';
import { describe, expect, it } from 'vitest';

type Layer = 'engine' | 'shared' | 'workers' | 'page' | 'root';
type Node = { type: string; start: number; [key: string]: unknown };

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const SRC = join(ROOT, 'src');

const MAY_IMPORT: Record<Layer, Layer[]> = {
  engine: ['engine'],
  shared: ['engine', 'shared'],
  workers: ['engine', 'shared', 'workers'],
  page: ['engine', 'shared', 'page'],
  root: ['engine', 'page', 'root'],
};

const WHY: Record<Layer, string> = {
  engine: 'engine/ is made from the Rust code in crates/, where everything belongs that needs no JavaScript.',
  shared: 'shared/ is what the page and the workers both load.',
  workers: 'A worker cannot load page code. Move what both sides need into shared/.',
  page: 'page/ reaches a worker only through page/workers.js, which starts it.',
  root: 'main.js starts the page, and docs.js is all that the documentation page needs.',
};

const PACKAGES = ['monaco-editor', '@xterm/xterm', '@xterm/addon-fit'];
const STORAGE = ['localStorage', 'sessionStorage', 'indexedDB'];
const DELETES_OLD_SAVES = 'src/page/old-saves.js';
const KEEPS_FILES = ['src/workers/assets.js', 'src/workers/offline.sw.js', 'src/workers/retired.sw.js'];
const PAGES = ['src/main.js', 'src/docs.js', 'src/docs.css', 'src/styles.css'];
const MADE_FROM_RUST = /^src\/engine\/(icons\.ttf|constants\.js|(page|probe)\.js|(page|probe|builder|runner|zstd)\.wasm)$/;
const PAGE_MODULE = 'src/engine/page.js';
const FOR_TESTS = /^src\/engine\/probe\./;
const CALLED_BY_RUST = 'src/page/browser.js';
const STARTS_WORKERS = 'src/page/workers.js';
const ALWAYS_OFFERED = ['default'];
const COMPILES = 'src/workers/builder.test-support.js';
const WORKER = /\.worker\.js$/;
const SNAKE_CASE = /^[a-z][a-z0-9]*(_[a-z0-9]+)+$/;

interface Reference {
  from: string;
  to: string;
  names: string[];
  viaUrl: boolean;
}

interface SourceFile {
  path: string;
  layer: Layer;
  test: boolean;
  references: Reference[];
  packages: string[];
  exports: string[];
  identifiers: { name: string; line: number; reference: boolean }[];
  newWorker: number[];
}

function walkFiles(dir: string, keep: (path: string) => boolean): string[] {
  return readdirSync(dir).flatMap((name) => {
    const path = join(dir, name);
    if (statSync(path).isDirectory()) return walkFiles(path, keep);
    return keep(path) ? [path] : [];
  });
}

const rel = (path: string) => relative(ROOT, path).split('\\').join('/');

function layerOf(path: string): Layer {
  const first = relative(SRC, path).split(/[\\/]/)[0];
  return first === 'engine' || first === 'shared' || first === 'workers' || first === 'page' ? first : 'root';
}

const packageName = (spec: string) => (spec.startsWith('@') ? spec.split('/').slice(0, 2).join('/') : spec.split('/')[0] ?? spec);

function resolveLocal(from: string, spec: string): string | null {
  const [file = spec] = spec.split('?');
  const path = resolve(dirname(from), file);
  return existsSync(path) && statSync(path).isFile() ? path : null;
}

function lineAt(source: string, offset: number) {
  let line = 1;
  for (let i = 0; i < offset; i++) if (source.charCodeAt(i) === 10) line++;
  return line;
}

function walk(node: unknown, visit: (node: Node, parent: Node | null, key: string) => void, parent: Node | null = null, key = '') {
  if (Array.isArray(node)) {
    for (const child of node) walk(child, visit, parent, key);
    return;
  }
  if (!node || typeof node !== 'object' || typeof (node as Node).type !== 'string') return;
  visit(node as Node, parent, key);
  for (const [k, child] of Object.entries(node)) if (child && typeof child === 'object') walk(child, visit, node as Node, k);
}

function isReference(parent: Node | null, key: string) {
  if (!parent) return true;
  if (parent.type === 'MemberExpression' && key === 'property') return parent.computed === true;
  if (key === 'key' && ['Property', 'PropertyDefinition', 'MethodDefinition'].includes(parent.type)) return parent.computed === true;
  return !['MetaProperty', 'ImportSpecifier', 'ExportSpecifier', 'LabeledStatement'].includes(parent.type);
}

function readSource(path: string): SourceFile {
  const source = readFileSync(path, 'utf8');
  const parsed = parseSync(path, source);
  if (parsed.errors.length) throw new Error(`${rel(path)} does not parse: ${parsed.errors[0]?.message}`);
  const file: SourceFile = {
    path: rel(path),
    layer: layerOf(path),
    test: /\.test(-support)?\.js$/.test(path),
    references: [],
    packages: [],
    exports: parsed.module.staticExports.flatMap((e) => e.entries.map((entry) => entry.exportName.name ?? 'default')),
    identifiers: [],
    newWorker: [],
  };
  const addSpecifier = (spec: string, names: string[], viaUrl = false) => {
    if (spec.startsWith('.')) {
      const target = resolveLocal(path, spec);
      if (!target) throw new Error(`${rel(path)} imports ${spec}, which does not exist`);
      file.references.push({ from: file.path, to: rel(target), names, viaUrl });
    } else file.packages.push(packageName(spec));
  };
  const namespaces = new Map<string, string[]>();
  for (const imp of parsed.module.staticImports) {
    const names = imp.entries.flatMap((e) => (e.importName.kind === 'Name' ? [e.importName.name!] : e.importName.kind === 'Default' ? ['default'] : []));
    for (const e of imp.entries) if (e.importName.kind === 'NamespaceObject') namespaces.set(e.localName.value, names);
    addSpecifier(imp.moduleRequest.value, names);
  }
  for (const { moduleRequest, importName } of parsed.module.staticExports.flatMap((e) => e.entries)) {
    if (moduleRequest) addSpecifier(moduleRequest.value, [importName.name ?? '*']);
  }
  walk(parsed.program, (node, parent, key) => {
    if (node.type === 'ImportExpression') {
      const arg = node.source as Node & { value?: unknown };
      if (arg.type === 'Literal' && typeof arg.value === 'string') addSpecifier(arg.value, ['*']);
    }
    if (node.type === 'NewExpression') {
      const callee = node.callee as Node & { name?: string };
      const args = node.arguments as (Node & { value?: unknown })[];
      if (callee.type === 'Identifier' && callee.name === 'Worker') file.newWorker.push(lineAt(source, node.start));
      if (callee.type === 'Identifier' && callee.name === 'URL' && args[0]?.type === 'Literal' && typeof args[0].value === 'string'
        && args[1] && source.slice(args[1].start, args[1].end as number) === 'import.meta.url') {
        addSpecifier(args[0].value, ['*'], true);
      }
    }
    if (node.type === 'Identifier') {
      file.identifiers.push({ name: node.name as string, line: lineAt(source, node.start), reference: isReference(parent, key) });
      const members = parent?.type === 'ImportNamespaceSpecifier' || !isReference(parent, key) ? undefined : namespaces.get(node.name as string);
      const property = parent?.property as (Node & { name?: string }) | undefined;
      members?.push(parent?.type === 'MemberExpression' && key === 'object' && !parent.computed && property?.name ? property.name : '*');
    }
  });
  return file;
}

const files = walkFiles(SRC, (p) => p.endsWith('.js')).map(readSource);
const byPath = new Map(files.map((f) => [f.path, f]));
const product = files.filter((f) => !f.test && f.layer !== 'engine');
const where = (f: SourceFile, line: number) => `${f.path}:${line}`;
const unique = (messages: string[]) => [...new Set(messages)];

describe('architecture', () => {
  it('keeps src/ to its four folders and the two pages', () => {
    const loose = walkFiles(SRC, () => true).filter((p) => layerOf(p) === 'root').map(rel).filter((p) => !PAGES.includes(p));
    expect(loose, 'Put each module in shared/, page/ or workers/ (see docs/how-it-works.md).').toEqual([]);
  });

  it('only imports downward: engine ← shared ← workers, and shared ← page', () => {
    const violations = product.flatMap((f) => f.references
      .filter((r) => !r.viaUrl)
      .map((r) => ({ r, target: layerOf(join(ROOT, r.to)) }))
      .filter(({ target }) => !MAY_IMPORT[f.layer].includes(target))
      .map(({ r, target }) => `${r.from} (${f.layer}) imports ${r.to} (${target}). ${WHY[f.layer]}`));
    expect(violations).toEqual([]);
  });

  it('keeps in engine/ only what Rust makes, and lets that call only one module', () => {
    const written = walkFiles(join(SRC, 'engine'), () => true).map(rel).filter((p) => !MADE_FROM_RUST.test(p));
    expect(written, WHY.engine).toEqual([]);
    const called = new Set(byPath.get(PAGE_MODULE)?.references.map((r) => r.to));
    expect([...called], 'Give a crate what it needs from the browser through web-sys, or through that module.').toEqual([CALLED_BY_RUST]);
  });

  it('leaves out of the site what only tests call', () => {
    const violations = product.flatMap((f) => f.references.filter((r) => FOR_TESTS.test(r.to)).map((r) => `${r.from} imports ${r.to}`));
    expect(violations, 'The page has everything in its own module.').toEqual([]);
  });

  it('uses packages only in page/', () => {
    const violations = product.flatMap((f) => f.packages
      .filter((name) => f.layer !== 'page' || !PACKAGES.includes(name))
      .map((name) => `${f.path} imports ${name}`));
    expect(violations, `page/ wraps ${PACKAGES.join(', ')} for Rust. Nothing else is in the site.`).toEqual([]);
  });

  it('starts workers in one module only, by URL', () => {
    const violations = [
      ...product.flatMap((f) => f.newWorker.filter(() => f.path !== STARTS_WORKERS).map((line) => `${where(f, line)} starts a Worker`)),
      ...files.flatMap((f) => f.references
        .filter((r) => WORKER.test(r.to) && (!r.viaUrl || f.path !== STARTS_WORKERS))
        .map((r) => `${r.from} loads ${r.to}`)),
    ];
    expect(violations, `Start a worker from ${STARTS_WORKERS} with new Worker(new URL('../workers/name.worker.js', import.meta.url), { type: 'module' }).`).toEqual([]);
  });

  it('touches browser storage only to delete what earlier versions saved', () => {
    const violations = product
      .filter((f) => f.path !== DELETES_OLD_SAVES)
      .flatMap((f) => f.identifiers.filter((id) => id.reference && STORAGE.includes(id.name)).map((id) => `${where(f, id.line)} uses ${id.name}`));
    expect(unique(violations), `Skeletal saves nothing. Only ${DELETES_OLD_SAVES} may touch storage.`).toEqual([]);
  });

  it('uses the browser\'s file cache only for files of the site', () => {
    const violations = product
      .filter((f) => !KEEPS_FILES.includes(f.path))
      .flatMap((f) => f.identifiers.filter((id) => id.reference && id.name === 'caches').map((id) => `${where(f, id.line)} uses ${id.name}`));
    expect(unique(violations), 'Only the site\'s own files may stay in the browser. Those modules keep them; nothing of the user belongs there.').toEqual([]);
  });

  it('names things in camelCase', () => {
    const violations = product.flatMap((f) => f.identifiers.filter((id) => SNAKE_CASE.test(id.name)).map((id) => `${where(f, id.line)} names ${id.name}`));
    expect(unique(violations), 'Only Rust and C++ use snake_case. Put a name that a library insists on in quotes.').toEqual([]);
  });

  it('exports only what another module imports', () => {
    const used = new Map<string, Set<string>>();
    for (const r of files.flatMap((f) => f.references)) {
      const names = used.get(r.to) ?? new Set<string>();
      for (const name of r.names) names.add(name);
      used.set(r.to, names);
    }
    const violations = [...product, ...files.filter((f) => f.path === PAGE_MODULE)].flatMap((f) => f.exports
      .filter((name) => !used.get(f.path)?.has(name) && !used.get(f.path)?.has('*'))
      .filter((name) => f.path !== PAGE_MODULE || !ALWAYS_OFFERED.includes(name))
      .map((name) => `${f.path} exports ${name}, which nothing imports`));
    expect(violations, 'Remove the export, or the code, instead of keeping it for later.').toEqual([]);
  });

  it('names the tests that compile real programs, so that npm test stays quick', () => {
    const violations = files
      .filter((f) => f.test && !f.path.endsWith('.compile.test.js') && f.references.some((r) => r.to === COMPILES))
      .map((f) => `${f.path} imports ${COMPILES}`);
    expect(violations, 'Name the file *.compile.test.js; npm run test:compile runs those.').toEqual([]);
  });

  it('has no import cycles', () => {
    const cycles: string[] = [];
    const state = new Map<string, 'open' | 'done'>();
    const visit = (path: string, trail: string[]) => {
      if (state.get(path) === 'done') return;
      if (state.get(path) === 'open') {
        cycles.push([...trail.slice(trail.indexOf(path)), path].join(' → '));
        return;
      }
      state.set(path, 'open');
      for (const r of byPath.get(path)?.references ?? []) if (!r.viaUrl && byPath.has(r.to)) visit(r.to, [...trail, path]);
      state.set(path, 'done');
    };
    for (const f of product) visit(f.path, []);
    expect(cycles, 'Move what both modules need into a module of its own.').toEqual([]);
  });
});
