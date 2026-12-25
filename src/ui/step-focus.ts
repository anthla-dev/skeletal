import type { KeyboardEvent } from 'react';

export function stepFocus(e: KeyboardEvent<HTMLElement>, role: 'tab' | 'treeitem' | 'menuitem', back: string, forward: string) {
  const items = [...e.currentTarget.querySelectorAll<HTMLElement>(`[role=${role}]`)];
  const at = items.indexOf(e.target as HTMLElement);
  const to = { [back]: at - 1, [forward]: at + 1, Home: 0, End: items.length - 1 }[e.key];
  if (at < 0 || to === undefined || e.ctrlKey || e.metaKey || e.altKey) return;
  e.preventDefault();
  items[(to + items.length) % items.length]?.focus();
}
