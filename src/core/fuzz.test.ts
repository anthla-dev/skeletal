import { describe, expect, it } from 'vitest';
import { SOURCE, fileRoom, isFileName, nameProblem } from './files';
import { AREAS, VIEWS, defaultLayout, moveView, reveal, withViews } from './layout';
import { LIMITS } from './limits';
import { compileCommand, defaultPrefs } from './prefs';
import { freshProblem } from './problem';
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
