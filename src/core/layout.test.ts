import { describe, expect, it } from 'vitest';
import { DEFAULT_VIEWS, defaultLayout, isVisible, moveView, reveal, sameLayout, sameViews, setArea, withViews } from './layout';

const WIDTH = 1280;
const ALL_VIEWS = { files: true, cases: true, output: true, terminal: true };

describe('layout', () => {
  it('puts test cases on the right, output with the terminal at the bottom, and a folded Explorer on the left', () => {
    const l = defaultLayout(WIDTH);
    expect(l.right.views).toEqual(['cases']);
    expect(l.bottom.views).toEqual(['output', 'terminal']);
    expect(l.left).toMatchObject({ views: ['files'], open: false });
    expect(l.right).toMatchObject({ active: 'cases', open: true });
    expect(l.bottom).toMatchObject({ active: 'terminal', open: true });
  });

  it('gives Test cases 42% of the window, between 320 and 720 pixels', () => {
    expect([600, 1280, 1500, 2000].map((w) => defaultLayout(w).right.size)).toEqual([320, 538, 630, 720]);
  });

  it('drops a view into another area at the place it was dropped', () => {
    const l = moveView(defaultLayout(WIDTH), 'cases', 'bottom', 1);
    expect(l.bottom).toMatchObject({ views: ['output', 'cases', 'terminal'], active: 'cases' });
    expect(moveView(defaultLayout(WIDTH), 'cases', 'bottom', 0).bottom.views).toEqual(['cases', 'output', 'terminal']);
  });

  it('tells whether two layouts look the same', () => {
    const l = defaultLayout(WIDTH);
    expect(sameLayout(l, JSON.parse(JSON.stringify(l)))).toBe(true);
    for (const patch of [{ open: false }, { active: 'output' as const }, { size: 241 }, { views: ['terminal', 'output'] as ('terminal' | 'output')[] }]) {
      expect(sameLayout(l, setArea(l, 'bottom', patch))).toBe(false);
    }
    expect(sameLayout(l, setArea(l, 'left', { open: true }))).toBe(false);
    expect(sameLayout(l, setArea(l, 'right', { size: 539 }))).toBe(false);
  });

  it('looks the same after a panel is turned on and off again', () => {
    const start = withViews(defaultLayout(WIDTH), DEFAULT_VIEWS);
    for (const view of ['files', 'cases', 'output'] as const) {
      const on = reveal(withViews(start, { ...DEFAULT_VIEWS, [view]: true }), view);
      expect(sameLayout(on, start)).toBe(false);
      expect(sameLayout(withViews(on, DEFAULT_VIEWS), start)).toBe(true);
    }
  });

  it('starts with only the terminal turned on, and tells whether the same panels are', () => {
    expect(DEFAULT_VIEWS).toEqual({ files: false, cases: false, output: false, terminal: true });
    expect(sameViews(DEFAULT_VIEWS, { ...DEFAULT_VIEWS })).toBe(true);
    expect(sameViews(DEFAULT_VIEWS, ALL_VIEWS)).toBe(false);
  });

  it('moves a view to another area, opens it there and selects the next tab where it left', () => {
    const l = moveView({ ...defaultLayout(WIDTH), bottom: { ...defaultLayout(WIDTH).bottom, active: 'output' } }, 'output', 'left');
    expect(l.left).toMatchObject({ views: ['files', 'output'], active: 'output', open: true });
    expect(l.bottom).toMatchObject({ views: ['terminal'], active: 'terminal' });
  });

  it('empties an area when its last view leaves', () => {
    const l = moveView(defaultLayout(WIDTH), 'cases', 'bottom', 0);
    expect(l.right).toMatchObject({ views: [], active: null });
    expect(l.bottom.views).toEqual(['cases', 'output', 'terminal']);
    expect(l.bottom.active).toBe('cases');
  });

  it('reorders tabs within an area, before the tab dropped on', () => {
    let l = moveView(defaultLayout(WIDTH), 'cases', 'bottom');
    expect(l.bottom.views).toEqual(['output', 'terminal', 'cases']);
    l = moveView(l, 'output', 'bottom', 2);
    expect(l.bottom.views).toEqual(['terminal', 'output', 'cases']);
    l = moveView(l, 'cases', 'bottom', 0);
    expect(l.bottom.views).toEqual(['cases', 'terminal', 'output']);
    l = moveView(l, 'cases', 'bottom');
    expect(l.bottom.views).toEqual(['terminal', 'output', 'cases']);
  });

  it('opens a collapsed area when a view is dropped into it', () => {
    const base = defaultLayout(WIDTH);
    const l = moveView({ ...base, bottom: { ...base.bottom, open: false } }, 'cases', 'bottom');
    expect(l.bottom.open).toBe(true);
    expect(isVisible(l, 'cases')).toBe(true);
  });

  it('reveals a view by opening its area and selecting its tab', () => {
    const base = defaultLayout(WIDTH);
    const l = reveal({ ...base, bottom: { ...base.bottom, open: false, active: 'terminal' } }, 'output');
    expect(l.bottom).toMatchObject({ open: true, active: 'output' });
    expect(reveal(l, 'output')).toBe(l);
  });

  it('leaves turned-off views out and keeps the rest where they were', () => {
    const l = withViews(moveView(defaultLayout(WIDTH), 'terminal', 'left'), { ...ALL_VIEWS, cases: false, terminal: false });
    expect(l.left).toMatchObject({ views: ['files'], active: 'files' });
    expect(l.right).toMatchObject({ views: [], active: null });
    expect(l.bottom).toMatchObject({ views: ['output'], active: 'output' });
  });

  it('puts a view that is turned back on in its home area', () => {
    const off = withViews(defaultLayout(WIDTH), { ...ALL_VIEWS, terminal: false });
    expect(off.bottom).toMatchObject({ views: ['output'], active: 'output' });
    const on = reveal(withViews(moveView(off, 'output', 'right'), ALL_VIEWS), 'terminal');
    expect(on.bottom).toMatchObject({ views: ['terminal'], active: 'terminal', open: true });
    expect(on.right.views).toEqual(['cases', 'output']);
  });
});
