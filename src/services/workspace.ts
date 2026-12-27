import { SOURCE, downloadName, fileRoom, fileText, hasFile, isCpp, isFileName, nextInputName } from '../core/files';
import { formatBytes } from '../core/format';
import { DEFAULT_VIEWS, defaultLayout, reveal, withViews, type ViewId } from '../core/layout';
import { LIMITS } from '../core/limits';
import { compileCommand, defaultPrefs, startPosition, startingCode, type EditorPrefs } from '../core/prefs';
import {
  freshProblem, hasCode, hasDetails, isFresh, newCaseId, textOf, withCase, withCaseChanged, withDefaultSettings, withFile, withRenamedFile, withText, withoutCase,
  type Problem, type TestCase,
} from '../core/problem';
import { problemFileName, readProblem, tooBigToSave, writeProblem } from '../core/problem-file';
import { IDLE_RUN, applyRunEvent, beginRun, casesToRun, forgetCase, isBusy, type RunScope, type RunState } from '../core/run';
import { toProblem } from '../core/statement';
import { ONLY_SOURCE, closeTab, openTab, renameTab, visibleTabs, type EditorTabs } from '../core/tabs';
import { helperTemplate, type HelperFile } from '../core/templates';
import type { Scope, Statement } from '../engine/contract';
import { startRun, type Run, type ShellHost } from '../engine/page.js';
import { createCodeHelp } from './code-help';
import { downloadFile } from './download';
import { createGccChecks } from './gcc-check';
import { DEFAULT_FONT_SIZE } from './platform';
import { createStore } from './store';

export interface Reveal {
  line: number;
  column?: number;
}

interface EditorRequests {
  reveal: Reveal | null;
  focus: number;
}

interface Previous {
  problem: Problem;
  tabs: EditorTabs;
  run: RunState;
}

type TerminalBridge = Omit<ShellHost, 'write' | 'columns' | 'clearScreen'>;

export const DEFAULT_PREFS = defaultPrefs(DEFAULT_FONT_SIZE);

const sameScopes = (a: Scope[], b: Scope[]) => a.length === b.length && a.every((s, i) => s.name === b[i]?.name && s.kind === b[i]?.kind);

export function createWorkspace() {
  const prefs = createStore(DEFAULT_PREFS);
  const views = createStore(DEFAULT_VIEWS);
  const layout = createStore(withViews(defaultLayout(window.innerWidth), DEFAULT_VIEWS));
  const tabs = createStore(ONLY_SOURCE);
  const problem = createStore(freshProblem(startingCode(DEFAULT_PREFS)));
  const run = createStore<RunState>(IDLE_RUN);
  const scopes = createStore<Scope[]>([]);
  const generation = createStore(0);
  const editor = createStore<EditorRequests>({ reveal: startPosition(problem.get().source), focus: 0 });
  const previous = createStore<Previous | null>(null);

  let active: { token: object; handle: Run } | null = null;
  let onDisk: Problem | null = null;

  const help = createCodeHelp(problem, prefs);
  const gcc = createGccChecks(problem);
  run.subscribe(() => help.hold(isBusy(run.get())));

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

  const focusEditor = () => editor.update((e) => ({ ...e, focus: e.focus + 1 }));

  const openFile = (name: string) => {
    tabs.set(openTab(shownTabs(), name));
    focusEditor();
  };

  const cancelRun = () => {
    active?.handle.cancel();
    active = null;
  };

  const clearResults = () => {
    cancelRun();
    run.set(IDLE_RUN);
  };

  const hasWork = () => !isFresh(problem.get(), startingCode(prefs.get()));

  const show = (next: Previous) => {
    clearResults();
    help.diagnostics.set([]);
    tabs.set(next.tabs);
    problem.set(next.problem);
    run.set(next.run);
    generation.update((n) => n + 1);
  };

  const replaceProblem = (next: Problem) => {
    if (hasWork() && (problem.get() !== onDisk || !previous.get())) {
      previous.set({ problem: problem.get(), tabs: tabs.get(), run: isBusy(run.get()) ? IDLE_RUN : run.get() });
    }
    show({ problem: next, tabs: ONLY_SOURCE, run: IDLE_RUN });
    revealInEditor(startPosition(next.source));
  };

  const setViewEnabled = (view: ViewId, on: boolean) => {
    if (view === 'cases' && !on) active?.handle.cancel();
    views.update((v) => ({ ...v, [view]: on }));
    layout.update((l) => withViews(l, views.get()));
    if (on) showView(view);
  };

  const runCases = (scope: RunScope) => {
    if (!views.get().cases) return;
    const p = problem.get();
    const tests = casesToRun(p.tests, run.get().cases, scope);
    if (!tests.length) return;
    active?.handle.cancel();
    run.update((s) => beginRun(s, tests.map((t) => t.id)));
    showView('cases');
    const token = {};
    const handle = startRun({ ...p, tests }, (event) => {
      if (active?.token !== token) return;
      if (event.type === 'finished' || event.type === 'failed') active = null;
      if (event.type === 'compiled' && !event.result.ok) showView('output');
      if (event.type === 'compiled' && !event.result.reason) help.built(p, event.result.diagnostics);
      run.update((s) => applyRunEvent(s, event));
    });
    active = { token, handle };
  };

  function makeFiles(names: HelperFile[]): boolean {
    const { files } = problem.get();
    const missing = names.filter((name) => !hasFile(files, name));
    if (Object.keys(files).length + missing.length > LIMITS.maxFiles) return false;
    for (const name of missing) setFile(name, helperTemplate(name, prefs.get().tabSize));
    if (missing[0]) openFile(missing[0]);
    return true;
  }

  const terminal: TerminalBridge = {
    source: () => problem.get().source,
    file: (name) => fileText(problem.get().files, name),
    fileNames: () => Object.keys(problem.get().files),
    allowsName: isFileName,
    isCode: isCpp,
    roomFor: (name) => fileRoom(problem.get().files, name),
    setFile,
    removeFile: (name) => setFile(name, null),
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
    gcc: gcc.checks,
    askGcc: gcc.ask,
    cancelGcc: gcc.cancel,
    intelligence: help.intelligence,
    scopes,
    generation,
    editor,
    edit,
    openFile,
    showView,
    focusEditor,

    previous,
    hasWork,

    wouldLoseWork: () => hasWork() || previous.get() !== null,

    newProblem: () => replaceProblem(freshProblem(startingCode(prefs.get()))),

    bringBackPrevious() {
      const back = previous.get();
      if (!back) return;
      previous.set(null);
      show(back);
    },

    async openProblem(file: File): Promise<string | null> {
      if (file.size > LIMITS.problemFileBytes) {
        return `Skeletal can’t open ${file.name}. It has ${formatBytes(file.size)}, and a problem file can hold ${formatBytes(LIMITS.problemFileBytes)}.`;
      }
      let contents: string;
      try {
        contents = await file.text();
      } catch {
        return `Your browser couldn’t read ${file.name}. It may have been moved or changed since you picked it.`;
      }
      const opened = readProblem(contents, freshProblem(startingCode(prefs.get())));
      if ('error' in opened) return `Skeletal can’t open ${file.name}. ${opened.error}`;
      replaceProblem(opened.problem);
      onDisk = opened.leftOut ? null : opened.problem;
      return opened.leftOut && `Opened ${file.name}, but some of it was left out: ${opened.leftOut}.`;
    },

    hasCode: () => hasCode(problem.get(), startingCode(prefs.get())),
    hasDetails: () => hasDetails(problem.get()),

    importProblem(statement: Statement, keepCode = false): string[] {
      const { source, files, std } = problem.get();
      const fresh = freshProblem(startingCode(prefs.get()));
      const { problem: imported, notes } = toProblem(statement, keepCode ? { ...fresh, source, files, std } : fresh);
      replaceProblem(imported);
      if (!views.get().cases) setViewEnabled('cases', true);
      return notes;
    },

    recover() {
      clearResults();
      tabs.set(ONLY_SOURCE);
      resetLayout();
    },

    runCases,

    makeFiles,

    stop: () => active?.handle.cancel(),

    download() {
      const p = problem.get();
      downloadFile(downloadName(p.name), new Blob([p.source], { type: 'text/x-c++src' }));
    },

    downloadProblem(): string | null {
      const p = problem.get();
      const contents = new Blob(writeProblem(p), { type: 'application/json' });
      const tooBig = tooBigToSave(contents.size);
      if (!tooBig) downloadFile(problemFileName(p.name), contents);
      return tooBig;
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

    jumpTo(line: number, file = SOURCE) {
      if (file !== SOURCE && fileText(problem.get().files, file) === undefined) return;
      tabs.set(openTab(shownTabs(), file));
      revealInEditor({ line });
    },

    resetLayout,

    setViewEnabled,

    resetPanels() {
      if (!DEFAULT_VIEWS.cases) active?.handle.cancel();
      views.set(DEFAULT_VIEWS);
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

    setScopes: (next: Scope[]) => scopes.update((s) => (sameScopes(next, s) ? s : next)),

    terminal,

    language: help.language,
  };
}

export type Workspace = ReturnType<typeof createWorkspace>;
