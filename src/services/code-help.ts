import type { Diagnostic } from '../core/diagnostics';
import { fromLspDiagnostics } from '../core/lsp';
import type { EditorPrefs } from '../core/prefs';
import type { Problem, Standard } from '../core/problem';
import { startClangd, type Clangd } from './clangd';
import { createLiveCheck } from './live-check';
import { createStore, type Store } from './store';

interface Intelligence {
  state: 'off' | 'loading' | 'ready' | 'failed';
  message: string | null;
}

export function createCodeHelp(problem: Store<Problem>, prefs: Store<EditorPrefs>) {
  const diagnostics = createStore<readonly Diagnostic[]>([]);
  const intelligence = createStore<Intelligence>({ state: 'off', message: null });
  const isReady = () => intelligence.get().state === 'ready';
  const isCurrent = (source: string, std: Standard) => problem.get().source === source && problem.get().std === std;
  const live = createLiveCheck((checked) => {
    if (isCurrent(checked.source, checked.std)) diagnostics.set(checked.diagnostics);
  });
  let clangd: Clangd | null = null;
  let clangdBehind = false;
  let held = false;
  let seen = { source: problem.get().source, std: problem.get().std };

  const start = () => {
    const { source, std } = problem.get();
    intelligence.set({ state: 'loading', message: null });
    const started = startClangd(std, source, {
      failed: (message) => {
        if (clangd !== started) return;
        clangd = null;
        intelligence.set({ state: 'failed', message });
      },
      diagnostics: (version, list) => {
        if (clangd !== started || version !== started.version()) return;
        if (intelligence.get().state === 'loading') intelligence.set({ state: 'ready', message: null });
        if (prefs.get().squiggles) diagnostics.set(fromLspDiagnostics(list));
      },
    });
    clangd = started;
  };

  const stop = () => {
    clangd?.stop();
    clangd = null;
    intelligence.set({ state: 'off', message: null });
  };

  const follow = () => {
    const wanted = prefs.get().clangd;
    const { state } = intelligence.get();
    if (wanted && !clangd && state === 'off') start();
    else if (!wanted && state !== 'off') stop();
    live.enable(prefs.get().squiggles && !isReady());
  };
  prefs.subscribe(follow);
  intelligence.subscribe(follow);
  follow();

  problem.subscribe(() => {
    const { source, std } = problem.get();
    const before = seen;
    if (source === before.source && std === before.std) return;
    seen = { source, std };
    if (std !== before.std) clangd?.standard(std);
    if (source !== before.source && held) clangdBehind = true;
    else if (source !== before.source) clangd?.change(source);
    live.edited(source, std);
  });

  const ask = (query: (c: Clangd) => Promise<unknown>): Promise<unknown> =>
    clangd && !clangdBehind && isReady() ? query(clangd).catch(() => null) : Promise.resolve(null);

  return {
    diagnostics,
    intelligence,

    hold(busy: boolean) {
      if (busy === held) return;
      held = busy;
      live.hold(busy);
      if (busy || !clangdBehind) return;
      clangdBehind = false;
      clangd?.change(problem.get().source);
    },

    built(source: string, std: Standard, found: readonly Diagnostic[]) {
      if (!isCurrent(source, std)) return;
      if (!isReady()) diagnostics.set(found);
      live.known(source, std);
    },

    language: {
      completion: (line: number, column: number, trigger: string | null) => ask((c) => c.completion(line, column, trigger)),
      hover: (line: number, column: number) => ask((c) => c.hover(line, column)),
      signatureHelp: (line: number, column: number) => ask((c) => c.signatureHelp(line, column)),
      definition: (line: number, column: number) => ask((c) => c.definition(line, column)),
    },
  };
}
