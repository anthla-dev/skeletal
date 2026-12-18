import type { Diagnostic } from '../core/diagnostics';
import { BRUTE, SOURCE, downloadName, fileText, nextInputName } from '../core/files';
import {
  ALL_VIEWS, defaultLayout, isEnabled, normalizeEnabledViews, normalizeLayout, reveal, withViews, type OptionalView, type ViewId,
} from '../core/layout';
import { LIMITS } from '../core/limits';
import { fromLspDiagnostics } from '../core/lsp';
import { defaultPrefs, normalizePrefs, startPosition, startingCode, type EditorPrefs } from '../core/prefs';
import {
  freshProblem, newCaseId, withCase, withCaseChanged, withDefaultSettings, withFile, withRenamedFile, withoutCase,
  type Problem, type TestCase,
} from '../core/problem';
import { IDLE_RUN, applyRunEvent, beginRun, casesToRun, forgetCase, type RunScope, type RunState } from '../core/run';
import { restoreProblem, savedAt } from '../core/saved-problem';
import { sameScopes, type Scope } from '../core/symbols';
import { ONLY_SOURCE, closeTab, normalizeTabs, openTab, renameTab } from '../core/tabs';
import { VERDICT_LABELS } from '../core/verdicts';
import { startClangd, type Clangd } from './clangd';
import { downloadText } from './download';
import { startRun, type RunHandle } from './judge';
import { createLiveCheck } from './live-check';
import { startStress, type StressEvent, type StressHandle } from './stress';
import { DEFAULT_FONT_SIZE } from './platform';
import type { ShellHost } from './shell';
import { LOCAL_KEYS, claimWriter, createSaver, loadSavedWorkspace, readLocal, writeLocal, type SaveStatus, type SavedWorkspace } from './storage';
import { createStore, persist } from './store';

export interface Reveal {
  line: number;
  column?: number;
}

export interface CursorState {
  line: number;
  column: number;
  selected: number;
  scopes: Scope[];
}

export interface StressState {
  phase: 'idle' | 'compiling' | 'running' | 'done';
  runs: number;
  message: string | null;
  found: boolean;
}

const STRESS_INPUT = 'stress-in';

const IDLE_STRESS: StressState = { phase: 'idle', runs: 0, message: null, found: false };

export const isStressing = (s: StressState) => s.phase === 'compiling' || s.phase === 'running';

interface Intelligence {
  state: 'off' | 'loading' | 'ready' | 'failed';
  message: string | null;
}

interface EditorRequests {
  reveal: Reveal | null;
  focus: number;
}

type TerminalBridge = Omit<ShellHost, 'write' | 'cols' | 'clearScreen'>;

export const DEFAULT_PREFS = defaultPrefs(DEFAULT_FONT_SIZE);


export function createWorkspace(saved: SavedWorkspace) {
  const prefs = persist(createStore(normalizePrefs(readLocal(LOCAL_KEYS.prefs), DEFAULT_PREFS)), (p) => writeLocal(LOCAL_KEYS.prefs, p));
  const views = persist(createStore(normalizeEnabledViews(readLocal(LOCAL_KEYS.views))), (v) => writeLocal(LOCAL_KEYS.views, v));
  const layout = persist(createStore(normalizeLayout(readLocal(LOCAL_KEYS.layout), window.innerWidth, views.get())), (l) => writeLocal(LOCAL_KEYS.layout, l));
  const tabs = persist(createStore(normalizeTabs(readLocal(LOCAL_KEYS.tabs))), (t) => writeLocal(LOCAL_KEYS.tabs, t));
  const saveStatus = createStore<SaveStatus>(saved.available ? 'saved' : 'unavailable');
  const saver = createSaver(saved.available, saveStatus.set, savedAt(saved.saved));
  const fresh = freshProblem(startingCode(prefs.get()));
  const problem = persist(createStore(restoreProblem(saved.saved, fresh) ?? fresh), saver.schedule);
  const run = createStore<RunState>(IDLE_RUN);
  const diagnostics = createStore<readonly Diagnostic[]>([]);
  const stress = createStore<StressState>(IDLE_STRESS);
  const intelligence = createStore<Intelligence>({ state: 'off', message: null });
  const cursor = createStore<CursorState>({ line: 1, column: 1, selected: 0, scopes: [] });
  const generation = createStore(0);
  const editor = createStore<EditorRequests>({
    reveal: problem.get().source === startingCode(prefs.get()) ? startPosition(problem.get().source) : null,
    focus: 0,
  });
  if (saved.fromBackup) saver.schedule(problem.get());
  const onWriter = (writer: boolean) => {
    saver.setWriter(writer);
    if (!writer) saveStatus.set('elsewhere');
    else if (saveStatus.get() === 'elsewhere') saveStatus.set('saved');
  };
  if (saved.available) claimWriter(onWriter);
  window.addEventListener('pagehide', saver.hide);
  document.addEventListener('visibilitychange', () => {
    if (document.visibilityState === 'hidden') saver.hide();
  });

  let active: { token: object; handle: RunHandle } | null = null;

  const isCurrent = (source: string, std: string) => problem.get().source === source && problem.get().std === std;
  const live = createLiveCheck((checked) => {
    if (isCurrent(checked.source, checked.std)) diagnostics.set(checked.diagnostics);
  });
  let clangd: Clangd | null = null;
  const syncClangd = () => {
    const wanted = prefs.get().clangd;
    if (wanted && !clangd && intelligence.get().state === 'off') {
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
    } else if (!wanted && intelligence.get().state !== 'off') {
      clangd?.stop();
      clangd = null;
      intelligence.set({ state: 'off', message: null });
    }
    live.enable(prefs.get().squiggles && intelligence.get().state !== 'ready');
  };
  prefs.subscribe(syncClangd);
  intelligence.subscribe(syncClangd);
  syncClangd();
  let busy = false;
  let clangdBehind = false;
  const ask = (query: (c: Clangd) => Promise<unknown>): Promise<unknown> =>
    clangd && !clangdBehind && intelligence.get().state === 'ready' ? query(clangd).catch(() => null) : Promise.resolve(null);
  const holdChecks = () => {
    const next = run.get().phase === 'compiling' || run.get().phase === 'running' || isStressing(stress.get());
    if (next === busy) return;
    live.hold((busy = next));
    if (!busy && clangdBehind) {
      clangdBehind = false;
      clangd?.change(problem.get().source);
    }
  };
  run.subscribe(holdChecks);
  stress.subscribe(holdChecks);
  let checkedSource = problem.get().source;
  let checkedStd = problem.get().std;
  problem.subscribe(() => {
    const { source, std } = problem.get();
    if (source === checkedSource && std === checkedStd) return;
    if (std !== checkedStd) clangd?.standard(std);
    if (source !== checkedSource && busy) clangdBehind = true;
    else if (source !== checkedSource) clangd?.change(source);
    checkedSource = source;
    checkedStd = std;
    live.edited(source, std);
  });

  const edit = (patch: Partial<Problem>) => problem.update((p) => ({ ...p, ...patch }));
  const revealInEditor = (at: Reveal | null) => editor.update((e) => ({ ...e, reveal: at }));
  const showView = (view: ViewId) => {
    if (!isEnabled(views.get(), view)) return false;
    layout.update((l) => reveal(l, view));
    return true;
  };

  const resetLayout = () => layout.set(withViews(defaultLayout(window.innerWidth), views.get()));

  const setFile = (name: string, text: string | null) => problem.update((p) => withFile(p, name, text));

  const openFile = (name: string) => {
    tabs.update((t) => openTab(t, name));
    editor.update((e) => ({ ...e, focus: e.focus + 1 }));
  };

  const cancelRun = () => {
    active?.handle.cancel();
    active = null;
  };

  let stressing: { token: object; handle: StressHandle } | null = null;

  const cancelStress = () => {
    stressing?.handle.cancel();
    stressing = null;
    if (isStressing(stress.get())) stress.update((s) => ({ ...s, phase: 'done', message: `Stopped after ${s.runs} matching runs`, found: false }));
  };

  const replaceProblem = (next: Problem) => {
    cancelRun();
    cancelStress();
    stress.set(IDLE_STRESS);
    run.set(IDLE_RUN);
    diagnostics.set([]);
    problem.set(next);
    generation.update((n) => n + 1);
  };

  const runCases = (scope: RunScope) => {
    if (!views.get().cases) return;
    const p = problem.get();
    const tests = casesToRun(p.tests, run.get().cases, scope);
    if (!tests.length) return;
    cancelStress();
    active?.handle.cancel();
    run.update((s) => beginRun(s, tests.map((t) => t.id)));
    showView('cases');
    const token = {};
    const handle = startRun({ ...p, tests }, (event) => {
      if (active?.token !== token) return;
      if (event.type === 'finished' || event.type === 'failed') active = null;
      if (event.type === 'compiled' && !event.result.ok) showView('output');
      if (event.type === 'compiled' && !event.result.reason && isCurrent(p.source, p.std)) {
        if (intelligence.get().state !== 'ready') diagnostics.set(event.result.diagnostics);
        live.known(p.source, p.std);
      }
      run.update((s) => applyRunEvent(s, event));
    });
    active = { token, handle };
  };

  const addFoundCase = (input: string, expected: string | null): string => {
    const id = newCaseId();
    problem.update((p) => withCase(p, id));
    const index = problem.get().tests.findIndex((t) => t.id === id);
    if (index < 0) {
      setFile(STRESS_INPUT, input);
      openFile(STRESS_INPUT);
      return `Test cases is full, so its input is in the file ${STRESS_INPUT}.`;
    }
    problem.update((p) => withCaseChanged(p, id, { input, expected: expected ?? '' }));
    if (expected !== null) runCases({ caseId: id });
    return `Its input is now Case ${index + 1}${expected === null ? '' : `, with ${BRUTE}’s output as expected`}.`;
  };

  const onStress = (token: object, event: StressEvent) => {
    if (stressing?.token !== token) return;
    if (event.type === 'compiling') return;
    if (event.type === 'progress') {
      stress.set({ phase: 'running', runs: event.runs, message: null, found: false });
      return;
    }
    stressing = null;
    const runs = stress.get().runs;
    if (event.type === 'passed') {
      stress.set({ phase: 'done', runs, message: `All ${event.runs} random tests matched ${BRUTE} (${(event.ms / 1000).toFixed(1)} s)`, found: false });
    } else if (event.type === 'failed') {
      stress.set({ phase: 'done', runs, message: event.message === 'stopped' ? `Stopped after ${runs} matching runs` : event.message, found: false });
    } else {
      const where = addFoundCase(event.input, event.expected);
      const what = event.expected === null ? event.reason : `${VERDICT_LABELS[event.verdict]}: ${event.reason}`;
      stress.set({ phase: 'done', runs, message: `Stress run ${event.run}: ${what}. ${where}`, found: true });
    }
  };

  const terminal: TerminalBridge = {
    source: () => problem.get().source,
    files: () => problem.get().files,
    setFile,
    openFile,
  };

  return {
    problem,
    saveStatus,
    prefs,
    views,
    layout,
    tabs,
    run,
    diagnostics,
    stress,
    intelligence,
    cursor,
    generation,
    editor,
    edit,
    setFile,
    openFile,
    showView,

    newProblem() {
      tabs.set(ONLY_SOURCE);
      replaceProblem(freshProblem(startingCode(prefs.get())));
      revealInEditor(startPosition(problem.get().source));
    },

    takeOver() {
      claimWriter((writer) => {
        if (!writer) return onWriter(false);
        void loadSavedWorkspace().then((latest) => {
          const restored = restoreProblem(latest.saved, problem.get());
          if (restored) replaceProblem(restored);
          onWriter(true);
          saver.schedule(problem.get());
        });
      }, true);
    },

    runCases,

    stressTest() {
      if (!views.get().cases) return;
      cancelRun();
      cancelStress();
      stress.set({ phase: 'compiling', runs: 0, message: null, found: false });
      showView('cases');
      const token = {};
      stressing = { token, handle: { cancel: () => {} } };
      stressing.handle = startStress(problem.get(), (event) => onStress(token, event));
    },

    stop() {
      active?.handle.cancel();
      cancelStress();
    },

    download() {
      const p = problem.get();
      downloadText(downloadName(p.name), p.source, 'text/x-c++src');
    },

    closeTab(name: string) {
      tabs.update((t) => closeTab(t, name));
    },

    newFile() {
      const files = problem.get().files;
      if (Object.keys(files).length >= LIMITS.maxFiles) return;
      const name = nextInputName(files);
      setFile(name, '');
      openFile(name);
    },

    renameFile(from: string, to: string) {
      const next = withRenamedFile(problem.get(), from, to);
      if (!next) return;
      problem.set(next);
      tabs.update((t) => renameTab(t, from, to));
    },

    deleteFile(name: string) {
      if (fileText(problem.get().files, name) === undefined) return;
      setFile(name, null);
      tabs.update((t) => closeTab(t, name));
    },

    jumpTo(line: number) {
      tabs.update((t) => openTab(t, SOURCE));
      revealInEditor({ line });
    },

    resetLayout,

    setViewEnabled(view: OptionalView, on: boolean) {
      if (view === 'cases' && !on) {
        active?.handle.cancel();
        cancelStress();
      }
      views.update((v) => ({ ...v, [view]: on }));
      layout.update((l) => withViews(l, views.get()));
      if (on) showView(view);
    },

    resetPanels() {
      views.set(ALL_VIEWS);
      resetLayout();
    },

    addCase(): string {
      const id = newCaseId();
      problem.update((p) => withCase(p, id));
      return id;
    },

    updateCase(id: string, patch: Partial<Omit<TestCase, 'id'>>) {
      problem.update((p) => withCaseChanged(p, id, patch));
    },

    removeCase(id: string) {
      problem.update((p) => withoutCase(p, id));
      run.update((s) => forgetCase(s, id));
    },

    copyOutputToExpected(id: string) {
      const s = run.get().cases[id];
      if (s?.status === 'done' && s.result.stdout !== undefined) problem.update((p) => withCaseChanged(p, id, { expected: s.result.stdout }));
    },

    updatePrefs(patch: Partial<EditorPrefs>) {
      const before = startingCode(prefs.get());
      prefs.update((p) => ({ ...p, ...patch }));
      const after = startingCode(prefs.get());
      if (after !== before && problem.get().source === before) {
        edit({ source: after });
        revealInEditor(startPosition(after));
      }
    },

    resetSettings() {
      problem.update(withDefaultSettings);
    },

    setCursor(next: CursorState) {
      cursor.update((c) => {
        const scopes = sameScopes(next.scopes, c.scopes) ? c.scopes : next.scopes;
        return next.line === c.line && next.column === c.column && next.selected === c.selected && scopes === c.scopes
          ? c
          : { ...next, scopes };
      });
    },

    terminal,

    language: {
      completion: (line: number, column: number, trigger: string | null) => ask((c) => c.completion(line, column, trigger)),
      hover: (line: number, column: number) => ask((c) => c.hover(line, column)),
      signatureHelp: (line: number, column: number) => ask((c) => c.signatureHelp(line, column)),
      definition: (line: number, column: number) => ask((c) => c.definition(line, column)),
    },
  };
}

export type Workspace = ReturnType<typeof createWorkspace>;
