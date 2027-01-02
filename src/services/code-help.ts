import type { Diagnostic } from '../core/diagnostics';
import type { EditorPrefs } from '../core/prefs';
import type { Problem } from '../core/problem';
import type { Intelligence } from '../engine/contract';
import { CodeHelp } from '../engine/page.js';
import { createStore, type Store } from './store';

export function createCodeHelp(problem: Store<Problem>, prefs: Store<EditorPrefs>) {
  const diagnostics = createStore<readonly Diagnostic[]>([]);
  const intelligence = createStore<Intelligence>({ state: 'off' });
  const help = new CodeHelp(problem.get(), (event) => {
    if ('diagnostics' in event) diagnostics.set(event.diagnostics);
    else intelligence.set(event.intelligence);
  });
  let seen = problem.get();

  const follow = () => help.follow(prefs.get().clangd, prefs.get().squiggles);
  prefs.subscribe(follow);
  follow();

  problem.subscribe(() => {
    const now = problem.get();
    const isSameCode = now.source === seen.source && now.std === seen.std && now.files === seen.files;
    seen = now;
    if (!isSameCode) help.edited(now);
  });

  return {
    diagnostics,
    intelligence,
    hold: (isHeld: boolean) => help.hold(isHeld),
    built: (p: Problem, found: readonly Diagnostic[]) => help.built(p, JSON.stringify(found)),
    language: help,
  };
}
