import { describe, expect, it } from 'vitest';
import { parse } from './command';
import { SOURCE, fileRoom, isFileName, nameProblem } from './files';
import { planCompile } from './gpp';
import { AREAS, VIEWS, defaultLayout, moveView, reveal, withViews } from './layout';
import { LIMITS } from './limits';
import { compileCommand, defaultPrefs } from './prefs';
import { freshProblem } from './problem';
import { enclosingScopes } from './symbols';
import { visibleTabs } from './tabs';

function rng(seed: number) {
  return () => {
    seed = (seed * 1664525 + 1013904223) >>> 0;
    return seed / 2 ** 32;
  };
}

const ALPHABET = ['a', 'b', ' ', '\t', '"', "'", '\\', '<', '>', '>>', '&&', ';', '|', '$', '(', ')', '{', '}', '#', '/', '*', '\n', '\r',
  '\x00', '\x1b', 'é', '😀', '__proto__', 'constructor', 'toString', '-o', '-D', '-Wl,', '-x', 'main.cpp', 'in1', '..', '.', '-std=c++17'];

function randomText(r: () => number, max = 60) {
  let s = '';
  const n = Math.floor(r() * max);
  for (let i = 0; i < n; i++) s += ALPHABET[Math.floor(r() * ALPHABET.length)];
  return s;
}

describe('fuzz: the command line parser', () => {
  it('never throws and only ever names real file names for redirects', () => {
    const r = rng(1);
    for (let i = 0; i < 20000; i++) {
      const out = parse(randomText(r));
      if ('error' in out) continue;
      for (const step of out) {
        expect(step.command.argv.length).toBeGreaterThan(0);
        if (step.command.stdout) expect(typeof step.command.stdout.file).toBe('string');
      }
    }
  });
});

describe('fuzz: g++ flags', () => {
  it('never throws, never writes over a source, and passes every other argument on', () => {
    const r = rng(2);
    for (let i = 0; i < 20000; i++) {
      const argv = Array.from({ length: Math.floor(r() * 8) }, () => ALPHABET[Math.floor(r() * ALPHABET.length)]!);
      const plan = planCompile('g++', argv, ['brute.cpp', 'in1']);
      if ('error' in plan) continue;
      expect([SOURCE, 'brute.cpp']).toContain(plan.source);
      expect([SOURCE, 'brute.cpp']).not.toContain(plan.output);
      expect(isFileName(plan.output)).toBe(true);
      expect(plan.args.every((a) => argv.includes(a))).toBe(true);
    }
  });
});

describe('size limits', () => {
  it('gives a file only the room the others leave', () => {
    const files = { a: 'x'.repeat(30 * 1048576), b: 'y' };
    expect(fileRoom(files, 'b')).toBe(2 * 1048576);
    expect(fileRoom(files, 'a')).toBe(LIMITS.fileChars);
    expect(fileRoom({}, 'new')).toBe(LIMITS.fileChars);
  });
});

describe('fuzz: file names', () => {
  it('only accepts short, plain names, and never an inherited one as existing', () => {
    const r = rng(4);
    for (let i = 0; i < 20000; i++) {
      const name = randomText(r, 6);
      if (isFileName(name)) expect(name).toMatch(/^[\w.+-]{1,64}$/);
      const problem = nameProblem(name, {});
      if (['toString', 'constructor', 'hasOwnProperty', 'valueOf'].includes(name)) expect(problem).toBeNull();
    }
    expect(isFileName('__proto__')).toBe(false);
    expect(visibleTabs({ open: ['toString', 'constructor'], active: 'constructor' }, freshProblem(''), false)).toEqual({ open: [], active: SOURCE });
  });
});

describe('fuzz: moving, showing and turning off panels', () => {
  it('always keeps every turned-on view in exactly one area, with one of its tabs showing', () => {
    const r = rng(5);
    const pick = <T>(from: readonly T[]) => from[Math.floor(r() * from.length)]!;
    for (let i = 0; i < 2000; i++) {
      let enabled = { files: true, cases: true, output: true, terminal: true };
      let l = defaultLayout(1280);
      for (let step = 0; step < 12; step++) {
        const view = pick(VIEWS);
        if (r() < 0.4) {
          enabled = { ...enabled, [view]: !enabled[view] };
          l = withViews(l, enabled);
        } else if (enabled[view]) {
          l = r() < 0.6 ? moveView(l, view, pick(AREAS), r() < 0.5 ? undefined : Math.floor(r() * 5)) : reveal(l, view);
        }
        expect(AREAS.flatMap((id) => l[id].views).sort()).toEqual(VIEWS.filter((v) => enabled[v]).sort());
        for (const id of AREAS) {
          const { active, views } = l[id];
          expect(active === null ? views.length === 0 : views.includes(active)).toBe(true);
        }
      }
    }
  });
});

describe('fuzz: the compile command', () => {
  it('is always one line, with nothing the terminal would take for a key', () => {
    const r = rng(11);
    for (let i = 0; i < 20000; i++) expect(compileCommand({ ...defaultPrefs(14), compileCommand: randomText(r) })).toMatch(/^\P{Cc}+$/u);
  });
});

describe('stress: breadcrumbs on hostile code', () => {
  const time = (fn: () => void) => {
    const t0 = performance.now();
    fn();
    return performance.now() - t0;
  };

  it('never throws on random code at random cursor positions', () => {
    const r = rng(6);
    for (let i = 0; i < 5000; i++) {
      const src = randomText(r, 200);
      expect(() => enclosingScopes(src, Math.floor(r() * (src.length + 2)))).not.toThrow();
    }
  });

  it.each([
    ['many unclosed calls', 'void f() {\n' + 'g('.repeat(100_000)],
    ['one long signature', 'int ' + 'a,'.repeat(100_000) + ') {'],
    ['parentheses then a brace', '('.repeat(50_000) + ')'.repeat(50_000) + ' {'],
    ['spaces and colons', 'x' + ' :: x'.repeat(50_000) + '() {'],
    ['deep nesting', '{'.repeat(200_000)],
    ['a long string', 'int main() { auto s = "' + 'a'.repeat(1_000_000) + '"; '],
    ['calls that never match a signature', 'a('.repeat(50_000) + ')x {'],
    ['a signature with many closing parentheses', 'f(' + ')'.repeat(100_000) + 'x {'],
    ['struct words everywhere', 'struct a '.repeat(50_000) + '( {'],
  ])('stays fast on %s', (_name, src) => {
    expect(time(() => enclosingScopes(src, src.length))).toBeLessThan(500);
  });
});
