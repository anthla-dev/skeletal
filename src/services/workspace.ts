import { BRUTE, GENERATOR, SOURCE, downloadName, fileText, hasFile, nextInputName } from '../core/files';
import { formatBytes } from '../core/format';
import { ALL_VIEWS, defaultLayout, reveal, withViews, type ViewId } from '../core/layout';
import { LIMITS } from '../core/limits';
import { compileCommand, defaultPrefs, startPosition, startingCode, type EditorPrefs } from '../core/prefs';
import {
  freshProblem, hasCode, hasDetails, isFresh, newCaseId, textOf, withCase, withCaseChanged, withDefaultSettings, withFile, withRenamedFile, withText, withoutCase,
  type Problem, type TestCase,
} from '../core/problem';
import { problemFileName, readProblem, tooBigToSave, writeProblem } from '../core/problem-file';
import { IDLE_RUN, applyRunEvent, beginRun, casesToRun, forgetCase, isBusy, type RunScope, type RunState } from '../core/run';
import { toProblem, type Statement } from '../core/statement';
import { sameScopes, type Scope } from '../core/symbols';
import { ONLY_SOURCE, closeTab, openTab, renameTab, visibleTabs, type EditorTabs } from '../core/tabs';
import { helperTemplate, missingForStress, type HelperFile } from '../core/templates';
import { createCodeHelp } from './code-help';
import { downloadFile } from './download';
import { createGccChecks } from './gcc-check';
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

interface Previous {
  problem: Problem;
  tabs: EditorTabs;
  run: RunState;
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
  const previous = createStore<Previous | null>(null);

  let active: { token: object; handle: RunHandle } | null = null;
  let onDisk: Problem | null = null;

  const help = createCodeHelp(problem, prefs);
  const stress = createStressTest((input, expected) => keepStressInput(input, expected));
  const gcc = createGccChecks(problem);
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
    stress.reset();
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
      if (event.type === 'compiled' && !event.result.reason) help.built(p, event.result.diagnostics);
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

  function makeFiles(names: HelperFile[]): boolean {
    const { files } = problem.get();
    const missing = names.filter((name) => !hasFile(files, name));
    if (Object.keys(files).length + missing.length > LIMITS.maxFiles) return false;
    for (const name of missing) setFile(name, helperTemplate(name, prefs.get().tabSize));
    if (missing[0]) openFile(missing[0]);
    return true;
  }

  function prepareStress(missing: HelperFile[]): string {
    if (!makeFiles(missing)) return `A stress test needs ${missing.join(' and ')}, but a problem can have at most ${LIMITS.maxFiles} files. Delete one first.`;
    const tasks = [missing.includes(GENERATOR) && `Let ${GENERATOR} print a random input.`, missing.includes(BRUTE) && `Let ${BRUTE} solve the problem slowly but surely.`];
    return [`Made ${missing.join(' and ')}.`, ...tasks.filter(Boolean), 'Then press Stress test again.'].join(' ');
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
    gcc: gcc.checks,
    askGcc: gcc.ask,
    cancelGcc: gcc.cancel,
    intelligence: help.intelligence,
    cursor,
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
      return notes;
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
      const missing = missingForStress(problem.get().files);
      if (missing.length) stress.say(prepareStress(missing));
      else stress.start(problem.get());
    },

    makeFiles,

    stop() {
      active?.handle.cancel();
      stress.cancel();
    },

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
