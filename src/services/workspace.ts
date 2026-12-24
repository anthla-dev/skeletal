import { BRUTE, SOURCE, downloadName, fileText, nextInputName } from '../core/files';
import { ALL_VIEWS, defaultLayout, reveal, withViews, type ViewId } from '../core/layout';
import { LIMITS } from '../core/limits';
import { compileCommand, defaultPrefs, startPosition, startingCode, type EditorPrefs } from '../core/prefs';
import {
  freshProblem, isFresh, newCaseId, textOf, withCase, withCaseChanged, withDefaultSettings, withFile, withRenamedFile, withText, withoutCase,
  type Problem, type TestCase,
} from '../core/problem';
import { IDLE_RUN, applyRunEvent, beginRun, casesToRun, forgetCase, isBusy, type RunScope, type RunState } from '../core/run';
import { sameScopes, type Scope } from '../core/symbols';
import { ONLY_SOURCE, closeTab, openTab, renameTab, visibleTabs } from '../core/tabs';
import { createCodeHelp } from './code-help';
import { downloadText } from './download';
import { startRun, type RunHandle } from './judge';
import { DEFAULT_FONT_SIZE } from './platform';
import type { ShellHost } from './shell';
import { createStore } from './store';
import { createStressTest, isStressing } from './stress-test';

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

const STRESS_INPUT = 'stress-in';

interface EditorRequests {
  reveal: Reveal | null;
  focus: number;
}

type TerminalBridge = Omit<ShellHost, 'write' | 'cols' | 'clearScreen'>;

export const DEFAULT_PREFS = defaultPrefs(DEFAULT_FONT_SIZE);

export function createWorkspace() {
  const prefs = createStore(DEFAULT_PREFS);
  const views = createStore(ALL_VIEWS);
  const layout = createStore(defaultLayout(window.innerWidth));
  const tabs = createStore(ONLY_SOURCE);
  const problem = createStore(freshProblem(startingCode(DEFAULT_PREFS)));
  const run = createStore<RunState>(IDLE_RUN);
  const cursor = createStore<CursorState>({ line: 1, column: 1, selected: 0, scopes: [] });
  const generation = createStore(0);
  const editor = createStore<EditorRequests>({ reveal: startPosition(problem.get().source), focus: 0 });

  let active: { token: object; handle: RunHandle } | null = null;

  const help = createCodeHelp(problem, prefs);
  const stress = createStressTest((input, expected) => keepStressInput(input, expected));
  const holdChecks = () => help.hold(isBusy(run.get()) || isStressing(stress.state.get()));
  run.subscribe(holdChecks);
  stress.state.subscribe(holdChecks);

  const edit = (patch: Partial<Problem>) => problem.update((p) => ({ ...p, ...patch }));
  const revealInEditor = (at: Reveal | null) => editor.update((e) => ({ ...e, reveal: at }));
  const showView = (view: ViewId) => {
    if (!views.get()[view]) return false;
    layout.update((l) => reveal(l, view));
    return true;
  };

  const resetLayout = () => layout.set(withViews(defaultLayout(window.innerWidth), views.get()));

  const setFile = (name: string, text: string | null) => problem.update((p) => withFile(p, name, text));

  const shownTabs = () => visibleTabs(tabs.get(), problem.get(), !views.get().files);

  const openFile = (name: string) => {
    tabs.set(openTab(shownTabs(), name));
    editor.update((e) => ({ ...e, focus: e.focus + 1 }));
  };

  const cancelRun = () => {
    active?.handle.cancel();
    active = null;
  };

  const clearResults = () => {
    cancelRun();
    stress.reset();
    run.set(IDLE_RUN);
  };

  const runCases = (scope: RunScope) => {
    if (!views.get().cases) return;
    const p = problem.get();
    const tests = casesToRun(p.tests, run.get().cases, scope);
    if (!tests.length) return;
    stress.cancel();
    active?.handle.cancel();
    run.update((s) => beginRun(s, tests.map((t) => t.id)));
    showView('cases');
    const token = {};
    const handle = startRun({ ...p, tests }, (event) => {
      if (active?.token !== token) return;
      if (event.type === 'finished' || event.type === 'failed') active = null;
      if (event.type === 'compiled' && !event.result.ok) showView('output');
      if (event.type === 'compiled' && !event.result.reason) help.built(p.source, p.std, event.result.diagnostics);
      run.update((s) => applyRunEvent(s, event));
    });
    active = { token, handle };
  };

  function keepStressInput(input: string, expected: string | null): string {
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
  }

  const terminal: TerminalBridge = {
    source: () => problem.get().source,
    files: () => problem.get().files,
    setFile,
    openFile,
    compileCommand: () => compileCommand(prefs.get()),
  };

  return {
    problem,
    prefs,
    views,
    layout,
    tabs,
    run,
    diagnostics: help.diagnostics,
    stress: stress.state,
    intelligence: help.intelligence,
    cursor,
    generation,
    editor,
    edit,
    openFile,
    showView,

    hasWork: () => !isFresh(problem.get(), startingCode(prefs.get())),

    newProblem() {
      clearResults();
      help.diagnostics.set([]);
      tabs.set(ONLY_SOURCE);
      problem.set(freshProblem(startingCode(prefs.get())));
      generation.update((n) => n + 1);
      revealInEditor(startPosition(problem.get().source));
    },

    recover() {
      clearResults();
      tabs.set(ONLY_SOURCE);
      resetLayout();
    },

    runCases,

    stressTest() {
      if (!views.get().cases) return;
      cancelRun();
      showView('cases');
      stress.start(problem.get());
    },

    stop() {
      active?.handle.cancel();
      stress.cancel();
    },

    download() {
      const p = problem.get();
      downloadText(downloadName(p.name), p.source, 'text/x-c++src');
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
      const shown = shownTabs();
      problem.set(next);
      tabs.set(renameTab(shown, from, to));
    },

    deleteFile(name: string) {
      if (fileText(problem.get().files, name) === undefined) return;
      const shown = shownTabs();
      setFile(name, null);
      tabs.set(closeTab(shown, name));
    },

    closeTab(name: string) {
      tabs.set(closeTab(shownTabs(), name));
    },

    write(tab: string, text: string): string {
      problem.update((p) => withText(p, tab, text));
      return textOf(problem.get(), tab) ?? text;
    },

    jumpTo(line: number) {
      tabs.update((t) => openTab(t, SOURCE));
      revealInEditor({ line });
    },

    resetLayout,

    setViewEnabled(view: ViewId, on: boolean) {
      if (view === 'cases' && !on) {
        active?.handle.cancel();
        stress.cancel();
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

    language: help.language,
  };
}

export type Workspace = ReturnType<typeof createWorkspace>;
