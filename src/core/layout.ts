export type ViewId = 'files' | 'cases' | 'output' | 'terminal';
export type AreaId = 'left' | 'right' | 'bottom';

export interface Area {
  views: ViewId[];
  active: ViewId | null;
  open: boolean;
  size: number;
}

export type Layout = Record<AreaId, Area>;

export const VIEWS: ViewId[] = ['files', 'cases', 'output', 'terminal'];
export const AREAS: AreaId[] = ['left', 'right', 'bottom'];

type EnabledViews = Record<ViewId, boolean>;
export const DEFAULT_VIEWS: EnabledViews = { files: false, cases: false, output: false, terminal: true };

export const VIEW_TITLES: Record<ViewId, string> = { files: 'Explorer', cases: 'Test cases', output: 'Output', terminal: 'Terminal' };
export const AREA_TITLES: Record<AreaId, string> = { left: 'left side bar', right: 'right side bar', bottom: 'bottom panel' };

export const SIDE_MIN = 220;
export const PANEL_MIN_HEIGHT = 120;
export const EDITOR_MIN_WIDTH = 320;
export const EDITOR_MIN_HEIGHT = 160;

export function defaultLayout(viewportWidth: number): Layout {
  return {
    left: { views: ['files'], active: 'files', open: false, size: 300 },
    right: { views: ['cases'], active: 'cases', open: true, size: Math.round(Math.min(720, Math.max(320, viewportWidth * 0.42))) },
    bottom: { views: ['output', 'terminal'], active: 'terminal', open: true, size: 240 },
  };
}

const HOME: Record<ViewId, AreaId> = { files: 'left', cases: 'right', output: 'bottom', terminal: 'bottom' };

export const sameViews = (a: EnabledViews, b: EnabledViews) => VIEWS.every((view) => a[view] === b[view]);

export function areaOf(layout: Layout, view: ViewId): AreaId {
  return AREAS.find((id) => layout[id].views.includes(view)) ?? HOME[view];
}

export const isVisible = (layout: Layout, view: ViewId) => {
  const area = layout[areaOf(layout, view)];
  return area.open && area.active === view;
};

function removeView(layout: Layout, view: ViewId): Layout {
  const id = areaOf(layout, view);
  const area = layout[id];
  const at = area.views.indexOf(view);
  const views = area.views.filter((v) => v !== view);
  const active = area.active === view ? views[Math.min(at, views.length - 1)] ?? null : area.active;
  return { ...layout, [id]: { ...area, views, active } };
}

export function moveView(layout: Layout, view: ViewId, to: AreaId, index?: number): Layout {
  const from = areaOf(layout, view);
  let insert = index ?? Number.POSITIVE_INFINITY;
  if (from === to && layout[from].views.indexOf(view) < insert) insert -= 1;
  const next = removeView(layout, view);
  const views = [...next[to].views];
  views.splice(Math.max(0, Math.min(insert, views.length)), 0, view);
  return { ...next, [to]: { ...next[to], views, active: view, open: true } };
}

export function withViews(layout: Layout, enabled: EnabledViews): Layout {
  return VIEWS.reduce((l, view) => {
    const present = AREAS.some((id) => l[id].views.includes(view));
    if (enabled[view] === present) return l;
    if (present) return removeView(l, view);
    const home = l[HOME[view]];
    return { ...l, [HOME[view]]: { ...home, views: [...home.views, view], active: home.active ?? view } };
  }, layout);
}

export function reveal(layout: Layout, view: ViewId): Layout {
  const id = areaOf(layout, view);
  const area = layout[id];
  if (area.open && area.active === view) return layout;
  return { ...layout, [id]: { ...area, open: true, active: view } };
}

export const setArea = (layout: Layout, id: AreaId, patch: Partial<Area>): Layout => ({ ...layout, [id]: { ...layout[id], ...patch } });

export function sameLayout(a: Layout, b: Layout) {
  return AREAS.every((id) => {
    const x = a[id];
    const y = b[id];
    if (!x.views.length && !y.views.length) return true;
    return x.open === y.open && x.active === y.active && x.views.join() === y.views.join() && x.size === y.size;
  });
}
