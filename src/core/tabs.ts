import { SOURCE, hasFile, type Files } from './files';

interface EditorTabs {
  open: string[];
  active: string;
}

export const ONLY_SOURCE: EditorTabs = { open: [], active: SOURCE };

export function visibleTabs(tabs: EditorTabs, files: Files, everyFile: boolean): EditorTabs {
  const open = tabs.open.filter((n) => hasFile(files, n));
  if (everyFile) open.push(...Object.keys(files).filter((n) => !open.includes(n)));
  return { open, active: open.includes(tabs.active) ? tabs.active : SOURCE };
}

export function openTab(tabs: EditorTabs, name: string): EditorTabs {
  return { open: name === SOURCE || tabs.open.includes(name) ? tabs.open : [...tabs.open, name], active: name };
}

export function closeTab(tabs: EditorTabs, name: string): EditorTabs {
  const i = tabs.open.indexOf(name);
  if (i < 0) return tabs;
  const open = tabs.open.filter((n) => n !== name);
  const active = tabs.active === name ? open[i - 1] ?? open[i] ?? SOURCE : tabs.active;
  return { open, active };
}

export const renameTab = (tabs: EditorTabs, from: string, to: string): EditorTabs => ({
  open: tabs.open.map((n) => (n === from ? to : n)),
  active: tabs.active === from ? to : tabs.active,
});
