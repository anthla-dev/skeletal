import type { Diagnostic } from '../core/diagnostics';
import { codeOf, sameCode, sameFiles } from '../core/includes';
import { fromLspDiagnostics } from '../core/lsp';
import type { EditorPrefs } from '../core/prefs';
import type { Problem } from '../core/problem';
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
  const live = createLiveCheck((checked) => {
    if (sameCode(checked, seen)) diagnostics.set(checked.diagnostics);
  });
  let clangd: Clangd | null = null;
  let clangdBehind = false;
  let held = false;
  let seen = codeOf(problem.get());
  let from = problem.get();

  const start = () => {
    intelligence.set({ state: 'loading', message: null });
    const started = startClangd(seen, {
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
    const now = problem.get();
    if (now.source === from.source && now.std === from.std && now.files === from.files) return;
    from = now;
    const before = seen;
    const code = codeOf(now);
    if (sameCode(code, before)) return;
    seen = code;
    if (code.std !== before.std) clangd?.standard(code.std);
    const edited = code.source !== before.source || !sameFiles(code.files, before.files);
    if (edited && held) clangdBehind = true;
    else if (edited) clangd?.change(code);
    live.edited(code);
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
      clangd?.change(seen);
    },

    built(p: Problem, found: readonly Diagnostic[]) {
      const code = codeOf(p);
      if (!sameCode(code, seen)) return;
      if (!isReady()) diagnostics.set(found);
      live.known(code);
    },

    language: {
      completion: (line: number, column: number, trigger: string | null) => ask((c) => c.completion(line, column, trigger)),
      hover: (line: number, column: number) => ask((c) => c.hover(line, column)),
      signatureHelp: (line: number, column: number) => ask((c) => c.signatureHelp(line, column)),
      definition: (line: number, column: number) => ask((c) => c.definition(line, column)),
    },
  };
}
