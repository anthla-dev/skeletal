import { existsSync, readFileSync, readdirSync, statSync } from 'node:fs';
import { dirname, join, relative, resolve } from 'node:path';
import { fileURLToPath } from 'node:url';
import { parseSync } from 'oxc-parser';
import { describe, expect, it } from 'vitest';

type Layer = 'engine' | 'core' | 'workers' | 'services' | 'ui' | 'root';
type Node = { type: string; start: number; [key: string]: unknown };

const ROOT = resolve(dirname(fileURLToPath(import.meta.url)), '..');
const SRC = join(ROOT, 'src');

const MAY_IMPORT: Record<Layer, Layer[]> = {
  engine: ['engine'],
  core: ['engine', 'core'],
  workers: ['engine', 'core', 'workers'],
  services: ['engine', 'core', 'services'],
  ui: ['engine', 'core', 'services', 'ui'],
  root: ['engine', 'core', 'services', 'ui'],
};

const WHY: Record<Layer, string> = {
  engine: 'engine/ is made from the Rust code in crates/. Put logic into a crate, or into core/ if it works on objects of the page.',
  core: 'core/ is plain logic that the page, the workers and the Node tests all run. Pass browser values in as parameters, or move the browser part to services/.',
  workers: 'A worker cannot load page code. Move what both sides need into core/.',
  services: 'services/ runs outside React. Expose a store or a callback for ui/ to use instead.',
  ui: 'ui/ reaches the workers only through services/.',
  root: 'main.tsx only wires the layers together.',
};

const PACKAGES: Record<Layer, string[]> = {
  engine: [],
  core: [],
  workers: [],
  services: [],
  ui: ['react', 'react-dom', 'monaco-editor', '@monaco-editor/react', '@xterm/xterm', '@xterm/addon-fit'],
  root: ['react', 'react-dom'],
};

const WIDGET_PACKAGES = ['monaco-editor', '@monaco-editor/react', '@xterm/xterm', '@xterm/addon-fit'];
const EFFECTS = ['useEffect', 'useLayoutEffect', 'useInsertionEffect'];
const STORAGE = ['localStorage', 'sessionStorage', 'indexedDB'];
const KEEPS_FILES = ['src/workers/assets.js', 'src/workers/offline.sw.js', 'src/workers/retired.sw.js'];
const PAGES = ['src/main.tsx', 'src/docs.js', 'src/docs.css'];
const MADE_FROM_RUST = /^src\/engine\/(contract\.ts|page\.(js|d\.ts|wasm)|(builder|runner|zstd)\.wasm)$/;
const PAGE_MODULE = 'src/engine/page.js';
const CALLED_BY_RUST = 'src/services/workers.js';
const ALWAYS_OFFERED = ['default', 'start'];
const COMPILES = 'src/workers/builder.test-support.js';
const WORKER = /\.worker\.js$/;
const PAGE_GLOBALS = [
  'window', 'document', 'navigator', 'self', 'globalThis', 'localStorage', 'sessionStorage', 'indexedDB', 'caches', 'fetch', 'Worker',
  'setTimeout', 'setInterval', 'requestAnimationFrame', 'performance', 'postMessage',
];
const SNAKE_CASE = /^[a-z][a-z0-9]*(_[a-z0-9]+)+$/;
const HOOK_NAME = /^use[A-Z]/;

interface Reference {
  from: string;
  to: string;
  names: string[];
  typeOnly: boolean;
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
  declared: { name: string; line: number }[];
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
  return first === 'engine' || first === 'core' || first === 'workers' || first === 'services' || first === 'ui' ? first : 'root';
}

const packageName = (spec: string) => (spec.startsWith('@') ? spec.split('/').slice(0, 2).join('/') : spec.split('/')[0] ?? spec);

function resolveLocal(from: string, spec: string): string | null {
  const [file = spec] = spec.split('?');
  const base = resolve(dirname(from), file);
  return [base, `${base}.ts`, `${base}.tsx`].find((candidate) => existsSync(candidate) && statSync(candidate).isFile()) ?? null;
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
  if ((parent.type === 'MemberExpression' && key === 'property') || (parent.type === 'TSQualifiedName' && key === 'right')) return parent.computed === true;
  if (key === 'key' && ['Property', 'PropertyDefinition', 'MethodDefinition', 'TSPropertySignature', 'TSMethodSignature'].includes(parent.type)) {
    return parent.computed === true;
  }
  return !['MetaProperty', 'ImportSpecifier', 'ExportSpecifier', 'LabeledStatement'].includes(parent.type);
}

function readSource(path: string): SourceFile {
  const source = readFileSync(path, 'utf8');
  const parsed = parseSync(path, source);
  if (parsed.errors.length) throw new Error(`${rel(path)} does not parse: ${parsed.errors[0]?.message}`);
  const file: SourceFile = {
    path: rel(path),
    layer: layerOf(path),
    test: /\.test(-support)?\.(ts|js)$/.test(path),
    references: [],
    packages: [],
    exports: parsed.module.staticExports.flatMap((e) => e.entries.map((entry) => entry.exportName.name ?? 'default')),
    identifiers: [],
    declared: [],
    newWorker: [],
  };
  const addSpecifier = (spec: string, names: string[], typeOnly: boolean, viaUrl: boolean) => {
    if (spec.startsWith('.')) {
      const target = resolveLocal(path, spec);
      if (!target) throw new Error(`${rel(path)} imports ${spec}, which does not exist`);
      file.references.push({ from: file.path, to: rel(target), names, typeOnly, viaUrl });
    } else file.packages.push(packageName(spec));
  };
  const namespaces = new Map<string, string[]>();
  for (const imp of parsed.module.staticImports) {
    const names = imp.entries.flatMap((e) => (e.importName.kind === 'Name' ? [e.importName.name!] : e.importName.kind === 'Default' ? ['default'] : []));
    for (const e of imp.entries) if (e.importName.kind === 'NamespaceObject') namespaces.set(e.localName.value, names);
    addSpecifier(imp.moduleRequest.value, names, imp.entries.length > 0 && imp.entries.every((e) => e.isType), false);
  }
  for (const { moduleRequest, importName, isType } of parsed.module.staticExports.flatMap((e) => e.entries)) {
    if (moduleRequest) addSpecifier(moduleRequest.value, [importName.name ?? '*'], isType, false);
  }
  walk(parsed.program, (node, parent, key) => {
    if (node.type === 'ImportExpression') {
      const arg = node.source as Node & { value?: unknown };
      if (arg.type === 'Literal' && typeof arg.value === 'string') addSpecifier(arg.value, ['*'], false, false);
    }
    if (node.type === 'NewExpression') {
      const callee = node.callee as Node & { name?: string };
      const args = node.arguments as (Node & { value?: unknown })[];
      if (callee.type === 'Identifier' && callee.name === 'Worker') file.newWorker.push(lineAt(source, node.start));
      if (callee.type === 'Identifier' && callee.name === 'URL' && args[0]?.type === 'Literal' && typeof args[0].value === 'string'
        && args[1] && source.slice(args[1].start, args[1].end as number) === 'import.meta.url') {
        addSpecifier(args[0].value, ['*'], false, true);
      }
    }
    if (node.type === 'Identifier') {
      file.identifiers.push({ name: node.name as string, line: lineAt(source, node.start), reference: isReference(parent, key) });
      const members = parent?.type === 'ImportNamespaceSpecifier' || !isReference(parent, key) ? undefined : namespaces.get(node.name as string);
      const property = parent?.property as (Node & { name?: string }) | undefined;
      members?.push(parent?.type === 'MemberExpression' && key === 'object' && !parent.computed && property?.name ? property.name : '*');
      const declares = (parent?.type === 'FunctionDeclaration' || parent?.type === 'VariableDeclarator') && key === 'id';
      const value = (parent?.value as Node | undefined)?.type ?? '';
      const names = ['Property', 'MethodDefinition', 'PropertyDefinition'].includes(parent?.type ?? '') && key === 'key' && parent?.computed !== true
        && ['FunctionExpression', 'ArrowFunctionExpression'].includes(value);
      if (declares || names) file.declared.push({ name: node.name as string, line: lineAt(source, node.start) });
    }
  });
  return file;
}

const files = walkFiles(SRC, (p) => /\.(ts|tsx|js)$/.test(p) && !p.endsWith('.d.ts')).map(readSource);
const byPath = new Map(files.map((f) => [f.path, f]));
const product = files.filter((f) => !f.test && f.path !== PAGE_MODULE);
const where = (f: SourceFile, line: number) => `${f.path}:${line}`;
const unique = (messages: string[]) => [...new Set(messages)];

describe('architecture', () => {
  it('keeps src/ to the five layers, the two pages and type declarations', () => {
    const loose = walkFiles(SRC, () => true)
      .filter((p) => layerOf(p) === 'root')
      .map(rel)
      .filter((p) => !PAGES.includes(p) && !p.endsWith('.d.ts'));
    expect(loose, 'Put each module in engine/, core/, workers/, services/ or ui/ (see docs/how-it-works.md).').toEqual([]);
  });

  it('only imports downward: engine ← core ← workers, core ← services ← ui', () => {
    const violations = product.flatMap((f) => f.references
      .filter((r) => !r.viaUrl)
      .map((r) => ({ r, target: layerOf(join(ROOT, r.to)) }))
      .filter(({ target }) => !MAY_IMPORT[f.layer].includes(target))
      .map(({ r, target }) => `${r.from} (${f.layer}) imports ${r.to} (${target}). ${WHY[f.layer]}`));
    expect(violations).toEqual([]);
  });

  it('keeps in engine/ only what Rust makes, and lets that call only the module that starts workers', () => {
    const written = walkFiles(join(SRC, 'engine'), () => true).map(rel).filter((p) => !MADE_FROM_RUST.test(p));
    expect(written, WHY.engine).toEqual([]);
    const called = new Set(byPath.get(PAGE_MODULE)?.references.map((r) => r.to));
    expect([...called], 'Give a crate what it needs from the browser through web-sys, or through that module.').toEqual([CALLED_BY_RUST]);
  });

  it('uses each package only in the layer that owns it', () => {
    const violations = product.flatMap((f) => f.packages
      .filter((pkg) => !PACKAGES[f.layer].includes(pkg) || (WIDGET_PACKAGES.includes(pkg) && !f.path.startsWith('src/ui/widgets/')))
      .map((pkg) => `${f.path} imports ${pkg}. ${WIDGET_PACKAGES.includes(pkg) ? 'Monaco and xterm are wrapped in src/ui/widgets/.' : `${f.layer}/ may use only: ${PACKAGES[f.layer].join(', ') || 'no packages'}.`}`));
    expect(violations).toEqual([]);
  });

  it('starts workers only from services/, by URL', () => {
    const violations = [
      ...product.flatMap((f) => f.newWorker.filter(() => f.layer !== 'services').map((line) => `${where(f, line)} starts a Worker outside services/`)),
      ...files.flatMap((f) => f.references
        .filter((r) => WORKER.test(r.to) && (!r.viaUrl || f.layer !== 'services'))
        .map((r) => `${r.from} loads ${r.to} ${r.viaUrl ? 'outside services/' : 'with import'}`)),
    ];
    expect(violations, "Start a worker from services/ with new Worker(new URL('../workers/name.worker.js', import.meta.url), { type: 'module' }).").toEqual([]);
  });

  it('keeps effects in ui/hooks and ui/widgets', () => {
    const violations = product
      .filter((f) => f.layer === 'ui' && !f.path.startsWith('src/ui/hooks/') && !f.path.startsWith('src/ui/widgets/'))
      .flatMap((f) => f.identifiers.filter((id) => EFFECTS.includes(id.name)).map((id) => `${where(f, id.line)} uses ${id.name}`));
    expect(unique(violations), 'Components do not call effects. Use a hook from src/ui/hooks (useStore, useEventListener, useModal, useDismiss, useLatest) or wrap the library in src/ui/widgets.').toEqual([]);
  });

  it('defines hooks only in ui/hooks', () => {
    const violations = product
      .filter((f) => !f.path.startsWith('src/ui/hooks/'))
      .flatMap((f) => f.declared.filter((d) => HOOK_NAME.test(d.name)).map((d) => `${where(f, d.line)} defines ${d.name}`));
    expect(violations, 'A name that starts with use is a React hook. Put hooks in src/ui/hooks; give anything else another name.').toEqual([]);
  });

  it('touches browser storage only in services/old-saves.ts', () => {
    const violations = product
      .filter((f) => f.path !== 'src/services/old-saves.ts')
      .flatMap((f) => f.identifiers.filter((id) => id.reference && STORAGE.includes(id.name)).map((id) => `${where(f, id.line)} uses ${id.name}`));
    expect(unique(violations), 'Skeletal saves nothing. services/old-saves.ts only deletes what earlier versions saved.').toEqual([]);
  });

  it('uses the browser\'s file cache only for files of the site', () => {
    const violations = product
      .filter((f) => !KEEPS_FILES.includes(f.path))
      .flatMap((f) => f.identifiers.filter((id) => id.reference && id.name === 'caches').map((id) => `${where(f, id.line)} uses ${id.name}`));
    expect(unique(violations), 'Only the site\'s own files may stay in the browser. Those modules keep them; nothing of the user belongs there.').toEqual([]);
  });

  it('keeps core/ free of page globals', () => {
    const violations = product
      .filter((f) => f.layer === 'core')
      .flatMap((f) => f.identifiers.filter((id) => id.reference && PAGE_GLOBALS.includes(id.name)).map((id) => `${where(f, id.line)} uses ${id.name}`));
    expect(unique(violations), WHY.core).toEqual([]);
  });

  it('names things in camelCase', () => {
    const violations = product.flatMap((f) => f.identifiers.filter((id) => SNAKE_CASE.test(id.name)).map((id) => `${where(f, id.line)} names ${id.name}`));
    expect(unique(violations), 'Only Rust and C++ use snake_case. Put a name that a library insists on in quotes.').toEqual([]);
  });

  it('gives no two modules the same name in other letters', () => {
    const seen = new Map<string, string>();
    const clashes = product.flatMap((f) => {
      const name = f.path.replace(/\.(tsx?|js)$/, '').toLowerCase();
      const other = seen.get(name);
      seen.set(name, f.path);
      return other ? [`${other} and ${f.path}`] : [];
    });
    expect(clashes, 'macOS and Windows take one for the other, and the build fails there. Rename one of them.').toEqual([]);
  });

  it('passes refs as props, as React 19 does', () => {
    const violations = files.flatMap((f) => f.identifiers.filter((id) => id.name === 'forwardRef').map((id) => `${where(f, id.line)} uses forwardRef`));
    expect(unique(violations), 'Declare ref: Ref<T> in the props instead.').toEqual([]);
  });

  it('exports only what another module imports', () => {
    const used = new Map<string, Set<string>>();
    for (const r of files.flatMap((f) => f.references)) {
      const names = used.get(r.to) ?? new Set<string>();
      for (const name of r.names) names.add(name);
      used.set(r.to, names);
    }
    const violations = files.filter((f) => !f.test).flatMap((f) => f.exports
      .filter((name) => !used.get(f.path)?.has(name) && !used.get(f.path)?.has('*'))
      .filter((name) => f.path !== PAGE_MODULE || !ALWAYS_OFFERED.includes(name))
      .map((name) => `${f.path} exports ${name}, which nothing imports`));
    expect(violations, 'Remove the export, or the code, instead of keeping it for later.').toEqual([]);
  });

  it('names the tests that compile real programs, so that npm test stays quick', () => {
    const violations = files
      .filter((f) => f.test && !/\.compile\.test\.(ts|js)$/.test(f.path) && f.references.some((r) => r.to === COMPILES))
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
