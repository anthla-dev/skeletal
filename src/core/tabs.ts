import { caseOf } from './case-text';
import { SOURCE } from './files';
import { textOf, type Problem } from './problem';

export interface EditorTabs {
  open: string[];
  active: string;
}

export const ONLY_SOURCE: EditorTabs = { open: [], active: SOURCE };

export function tabTitle(p: Problem, name: string): string {
  const at = caseOf(name);
  if (!at) return name;
  const number = p.tests.findIndex((t) => t.id === at.id) + 1;
  const expected = p.checker === 'interactive' || p.checker === 'custom' ? 'answer' : 'expected output';
  return `Case ${number} ${at.field === 'input' ? 'input' : expected}`;
}

export function visibleTabs(tabs: EditorTabs, p: Problem, everyFile: boolean): EditorTabs {
  const open = tabs.open.filter((n) => textOf(p, n) !== undefined);
  if (everyFile) open.push(...Object.keys(p.files).filter((n) => !open.includes(n)));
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
