import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { caseTab } from '../core/case-text';
import type { Code } from '../core/includes';
import { defaultLayout, isVisible, moveView } from '../core/layout';
import { defaultTemplate, startPosition } from '../core/prefs';
import type { CompileResult, RunEvent } from '../core/run';
import { createWorkspace } from './workspace';

const STRESS_FILES = { 'gen.cpp': 'int main() {}', 'brute.cpp': 'int main() {}' };

const fake = vi.hoisted(() => ({
  runs: [] as { tests: string[]; emit: (event: unknown) => void; cancelled: boolean }[],
  downloads: [] as { name: string; contents: Blob }[],
  stresses: [] as { emit: (event: unknown) => void; cancelled: boolean }[],
  clangd: [] as {
    std: string;
    source: string;
    calls: string[];
    version: number;
    stopped: boolean;
    on: { failed: (message: string) => void; diagnostics: (version: number, list: unknown[]) => void };
  }[],
  live: {
    calls: [] as string[],
    report: (_checked: { source: string; std: string; files: object; diagnostics: unknown[] }) => {},
  },
}));

vi.mock('./live-check', () => ({
  createLiveCheck: (report: typeof fake.live.report) => {
    fake.live.report = report;
    return {
      edited: ({ source, std, files }: Code) => fake.live.calls.push(['edited', source, std, ...Object.keys(files)].join(' ')),
      known: ({ source, std, files }: Code) => fake.live.calls.push(['known', source, std, ...Object.keys(files)].join(' ')),
      hold: (busy: boolean) => fake.live.calls.push(`hold ${busy}`),
      enable: (on: boolean) => fake.live.calls.push(`enable ${on}`),
    };
  },
}));

vi.mock('./judge', () => ({
  startRun: (request: { tests: { id: string }[] }, onEvent: (event: unknown) => void) => {
    const run = { tests: request.tests.map((t) => t.id), emit: onEvent, cancelled: false };
    fake.runs.push(run);
    return { cancel: () => { run.cancelled = true; } };
  },
}));

vi.mock('./stress', () => ({
  startStress: (_request: unknown, onEvent: (event: unknown) => void) => {
    const stress = { emit: onEvent, cancelled: false };
    fake.stresses.push(stress);
    onEvent({ type: 'compiling' });
    return { cancel: () => { stress.cancelled = true; } };
  },
}));

vi.mock('./clangd', () => ({
  startClangd: ({ std, source }: Code, on: (typeof fake.clangd)[number]['on']) => {
    const c = { std, source, calls: [] as string[], version: 1, stopped: false, on };
    fake.clangd.push(c);
    return {
      version: () => c.version,
      change: (code: Code) => { c.version++; c.calls.push(['change', code.source, ...Object.values(code.files)].join(' ')); },
      standard: (next: string) => c.calls.push(`standard ${next}`),
      completion: async (line: number, column: number, trigger: string | null) => ({ asked: `completion ${line}:${column} ${trigger}` }),
      hover: async () => ({ asked: 'hover' }),
      signatureHelp: async () => ({ asked: 'signatureHelp' }),
      definition: async () => { throw new Error('gone'); },
      stop: () => { c.stopped = true; },
    };
  },
}));

vi.mock('./download', () => ({
  downloadFile: (name: string, contents: Blob) => fake.downloads.push({ name, contents }),
}));

vi.mock('./platform', () => ({ DEFAULT_FONT_SIZE: 14 }));

const WIDTH = 1280;

const compiled = (ok: boolean): RunEvent => ({
  type: 'compiled',
  result: { ok, cached: false, timeMs: 100, output: '', reason: null, diagnostics: [] } satisfies CompileResult,
});

const finished: RunEvent = { type: 'finished', summary: { verdict: 'AC', passed: 1, total: 1, maxTimeMs: 1, maxMemoryKb: 1, firstFailed: null } };

beforeEach(() => {
  fake.runs = [];
  fake.downloads = [];
  fake.live.calls = [];
  fake.stresses = [];
  fake.clangd = [];
  vi.stubGlobal('window', { innerWidth: WIDTH });
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('workspace', () => {
  it('starts a fresh problem from the template with the cursor on its blank line', () => {
    const w = createWorkspace();
    expect(w.problem.get().source).toBe(defaultTemplate(4));
    expect(w.editor.get().reveal).toEqual(startPosition(defaultTemplate(4)));
    expect(w.layout.get()).toEqual(defaultLayout(WIDTH));
    expect(w.views.get()).toEqual({ files: true, cases: true, output: true, terminal: true });
  });

  it('runs the cases, shows Test cases, and shows Output when the build fails', () => {
    const w = createWorkspace();
    w.layout.set({ ...w.layout.get(), right: { ...w.layout.get().right, open: false }, bottom: { ...w.layout.get().bottom, active: 'terminal' } });
    w.runCases('all');
    expect(fake.runs).toHaveLength(1);
    expect(fake.runs[0]!.tests).toEqual(w.problem.get().tests.map((t) => t.id));
    expect(w.run.get().phase).toBe('compiling');
    expect(isVisible(w.layout.get(), 'cases')).toBe(true);
    fake.runs[0]!.emit(compiled(false));
    expect(isVisible(w.layout.get(), 'output')).toBe(true);
    expect(w.run.get().compile?.ok).toBe(false);
  });

  it('cancels the old run when a new one starts and ignores its late events', () => {
    const w = createWorkspace();
    w.runCases('all');
    w.runCases('all');
    expect(fake.runs.map((r) => r.cancelled)).toEqual([true, false]);
    fake.runs[0]!.emit(compiled(false));
    expect(w.run.get().compile).toBeNull();
    fake.runs[1]!.emit(compiled(true));
    fake.runs[1]!.emit(finished);
    expect(w.run.get().phase).toBe('done');
    w.stop();
    expect(fake.runs[1]!.cancelled).toBe(false);
  });

  it('neither runs nor shows a panel that is turned off', () => {
    const w = createWorkspace();
    w.setViewEnabled('cases', false);
    w.runCases('all');
    expect(fake.runs).toHaveLength(0);
    expect(w.showView('cases')).toBe(false);
    w.setViewEnabled('cases', true);
    w.setViewEnabled('output', false);
    w.runCases('all');
    fake.runs[0]!.emit(compiled(false));
    expect(w.layout.get().bottom.views).toEqual(['terminal']);
    expect(w.showView('output')).toBe(false);
    expect(w.showView('files')).toBe(true);
  });

  it('stops the run when Test cases is turned off, and shows a panel that is turned back on', () => {
    const w = createWorkspace();
    w.runCases('all');
    w.setViewEnabled('output', false);
    w.setViewEnabled('output', true);
    expect(fake.runs[0]!.cancelled).toBe(false);
    w.setViewEnabled('cases', false);
    expect(fake.runs[0]!.cancelled).toBe(true);
    fake.runs[0]!.emit({ type: 'failed', message: 'cancelled' });
    expect(w.run.get().phase).toBe('done');
    w.setViewEnabled('terminal', false);
    w.layout.set({ ...w.layout.get(), bottom: { ...w.layout.get().bottom, open: false } });
    w.setViewEnabled('terminal', true);
    expect(isVisible(w.layout.get(), 'terminal')).toBe(true);
    w.setViewEnabled('cases', true);
    expect(isVisible(w.layout.get(), 'cases')).toBe(true);
  });

  it('resets the layout around the switches, and resets the panels to everything on', () => {
    const w = createWorkspace();
    w.setViewEnabled('terminal', false);
    w.layout.set(moveView(w.layout.get(), 'output', 'left'));
    w.resetLayout();
    expect(w.layout.get().bottom.views).toEqual(['output']);
    expect(w.views.get().terminal).toBe(false);
    w.resetPanels();
    expect(w.views.get()).toEqual({ files: true, cases: true, output: true, terminal: true });
    expect(w.layout.get()).toEqual(defaultLayout(WIDTH));
  });

  it('starts a new problem: stops the run, clears results and tabs, and tells the terminal', () => {
    const w = createWorkspace();
    w.edit({ name: 'Old', source: 'int main() {}\n' });
    w.newFile();
    w.runCases('all');
    w.newProblem();
    expect(fake.runs[0]!.cancelled).toBe(true);
    expect(w.run.get().phase).toBe('idle');
    expect([w.problem.get().name, w.problem.get().source, w.problem.get().files]).toEqual(['', defaultTemplate(4), {}]);
    expect(w.tabs.get()).toEqual({ open: [], active: 'main.cpp' });
    expect(w.generation.get()).toBe(1);
    expect(w.editor.get().reveal).toEqual(startPosition(defaultTemplate(4)));
    fake.runs[0]!.emit(compiled(true));
    expect(w.run.get().compile).toBeNull();
  });

  it('recovers from an error in the page: keeps the work and the settings, and clears what may have caused it', () => {
    const w = createWorkspace();
    w.edit({ source: 'int main() {}', name: 'A. Broken', files: STRESS_FILES });
    w.newFile();
    w.updatePrefs({ fontSize: 20 });
    w.setViewEnabled('files', false);
    w.layout.update((l) => moveView(l, 'cases', 'bottom'));
    w.runCases('all');
    w.stressTest();
    const kept = w.problem.get();
    w.recover();
    expect(w.problem.get()).toBe(kept);
    expect(w.prefs.get().fontSize).toBe(20);
    expect(w.views.get().files).toBe(false);
    expect(w.run.get()).toEqual({ phase: 'idle', caseIds: [], cases: {}, compile: null, summary: null, error: null });
    expect(w.stress.get().phase).toBe('idle');
    expect(fake.runs.at(-1)?.cancelled).toBe(true);
    expect(fake.stresses.at(-1)?.cancelled).toBe(true);
    expect(w.tabs.get().open).toEqual([]);
    expect(w.layout.get().right.views).toEqual(['cases']);
  });

  it('adds, renames and deletes input files along with their tabs, and jumps to a line of main.cpp', () => {
    const w = createWorkspace();
    w.newFile();
    w.newFile();
    expect(Object.keys(w.problem.get().files)).toEqual(['in1', 'in2']);
    expect(w.tabs.get()).toEqual({ open: ['in1', 'in2'], active: 'in2' });
    expect(w.editor.get().focus).toBe(2);
    w.renameFile('in1', 'sample');
    expect(w.tabs.get().open).toEqual(['sample', 'in2']);
    w.renameFile('in2', 'sample');
    expect(Object.keys(w.problem.get().files).sort()).toEqual(['in2', 'sample']);
    w.deleteFile('in2');
    w.deleteFile('nope');
    expect(w.tabs.get()).toEqual({ open: ['sample'], active: 'sample' });
    w.jumpTo(7);
    expect([w.tabs.get().active, w.editor.get().reveal]).toEqual(['main.cpp', { line: 7 }]);
  });

  it('keeps tabs in place without the Explorer, where files made in the terminal have tabs too', () => {
    const w = createWorkspace();
    w.setViewEnabled('files', false);
    expect(w.showView('files')).toBe(false);
    expect(w.layout.get().left.views).toEqual([]);
    for (const name of ['out1', 'out2', 'out3']) w.terminal.setFile(name, '5\n');
    w.openFile('out2');
    expect(w.tabs.get()).toEqual({ open: ['out1', 'out2', 'out3'], active: 'out2' });
    w.terminal.setFile('out4', '6\n');
    w.renameFile('out3', 'answer');
    expect(w.tabs.get().open).toEqual(['out1', 'out2', 'answer', 'out4']);
    w.deleteFile('out2');
    expect(w.tabs.get()).toEqual({ open: ['out1', 'answer', 'out4'], active: 'out1' });
    w.setViewEnabled('files', true);
    expect(isVisible(w.layout.get(), 'files')).toBe(true);
  });

  it('adds a case and runs one case, or nothing when it is gone', () => {
    const w = createWorkspace();
    const id = w.addCase();
    expect(w.problem.get().tests.map((t) => t.id)).toEqual([w.problem.get().tests[0]!.id, id]);
    w.runCases({ caseId: 'missing' });
    expect(fake.runs).toHaveLength(0);
    w.runCases({ caseId: id });
    expect(fake.runs[0]!.tests).toEqual([id]);
  });

  it('opens a case’s text in a tab that can close without touching the case', () => {
    const w = createWorkspace();
    const first = w.problem.get().tests[0]!.id;
    const second = w.addCase();
    w.updateCase(first, { input: '5\n' });
    w.newFile();
    w.openFile(caseTab(first, 'input'));
    w.openFile(caseTab(second, 'expected'));
    expect(w.editor.get().focus).toBe(3);
    w.write(caseTab(second, 'expected'), '7\n');
    w.write('in1', '1\n');
    expect(w.problem.get().tests).toEqual([{ id: first, input: '5\n', expected: '' }, { id: second, input: '', expected: '7\n' }]);
    expect(w.problem.get().files).toEqual({ in1: '1\n' });
    w.closeTab(caseTab(second, 'expected'));
    expect(w.tabs.get()).toEqual({ open: ['in1', caseTab(first, 'input')], active: caseTab(first, 'input') });
    expect(w.problem.get().tests[1]!.expected).toBe('7\n');
    w.removeCase(first);
    w.openFile('in1');
    expect(w.tabs.get()).toEqual({ open: ['in1'], active: 'in1' });
  });

  it('makes no more files than the limit allows', () => {
    const w = createWorkspace();
    for (let i = 0; i < 60; i++) w.newFile();
    expect(Object.keys(w.problem.get().files)).toHaveLength(50);
  });

  it('keeps the cursor state, and its scopes, the same object while nothing changes', () => {
    const w = createWorkspace();
    const scope = { kind: 'function' as const, name: 'main' };
    w.setCursor({ line: 3, column: 5, selected: 0, scopes: [scope] });
    const first = w.cursor.get();
    w.setCursor({ line: 3, column: 5, selected: 0, scopes: [{ ...scope }] });
    expect(w.cursor.get()).toBe(first);
    for (const patch of [{ line: 4 }, { column: 6 }, { selected: 2 }]) {
      w.setCursor({ ...first, ...patch, scopes: [{ ...scope }] });
      expect(w.cursor.get()).toMatchObject(patch);
      expect(w.cursor.get().scopes).toBe(first.scopes);
      w.setCursor(first);
    }
    w.setCursor({ ...first, scopes: [{ kind: 'type', name: 'Seg' }] });
    expect(w.cursor.get().scopes).toEqual([{ kind: 'type', name: 'Seg' }]);
  });

  it('copies a case’s output into its expected output only once it has run', () => {
    const w = createWorkspace();
    const id = w.problem.get().tests[0]!.id;
    w.copyOutputToExpected(id);
    expect(w.problem.get().tests[0]!.expected).toBe('');
    w.runCases('all');
    fake.runs[0]!.emit({ type: 'caseFinished', result: { id, verdict: 'RAN', reason: '', stdout: '42\n' } });
    w.copyOutputToExpected(id);
    expect(w.problem.get().tests[0]!.expected).toBe('42\n');
    w.removeCase(id);
    expect(w.run.get().cases[id]).toBeUndefined();
  });

  it('follows a new tab size in untouched template code but leaves edited code alone', () => {
    const w = createWorkspace();
    w.updatePrefs({ tabSize: 2 });
    expect(w.problem.get().source).toBe(defaultTemplate(2));
    expect(w.editor.get().reveal).toEqual(startPosition(defaultTemplate(2)));
    w.edit({ source: 'mine' });
    w.updatePrefs({ tabSize: 4 });
    expect(w.problem.get().source).toBe('mine');
  });

  it('downloads the code named after the problem', async () => {
    const w = createWorkspace();
    w.edit({ name: 'A. Watermelon', source: 'code' });
    w.download();
    expect(fake.downloads).toHaveLength(1);
    expect(await fake.downloads[0]!.contents.text()).toBe('code');
    expect(fake.downloads[0]!.name).toMatch(/\.cpp$/);
  });

  it('downloads a whole problem, and opens it again as it was', async () => {
    const w = createWorkspace();
    w.edit({ name: 'A. Watermelon', source: 'code', timeLimitMs: 1000 });
    w.updateCase(w.problem.get().tests[0]!.id, { input: '8', expected: 'YES' });
    w.newFile();
    const saved = w.problem.get();
    expect(w.downloadProblem()).toBeNull();
    expect(fake.downloads[0]!.name).toBe('A_Watermelon.skeletal.json');
    w.newProblem();
    const before = w.generation.get();
    expect(await w.openProblem(new File([fake.downloads[0]!.contents], 'A.json'))).toBeNull();
    const back = w.problem.get();
    expect({ ...back, tests: [] }).toEqual({ ...saved, tests: [] });
    expect(back.tests[0]).toMatchObject({ input: '8', expected: 'YES' });
    expect(w.generation.get()).toBe(before + 1);
    expect(w.tabs.get()).toEqual({ open: [], active: 'main.cpp' });
  });

  it('leaves the problem alone when a file can’t be opened, and says what was left out of one that can', async () => {
    const w = createWorkspace();
    w.edit({ source: 'mine' });
    const mine = w.problem.get();
    expect(await w.openProblem(new File(['int main() {}'], 'main.cpp'))).toBe('Skeletal can’t open main.cpp. It isn’t a problem saved with Download problem.');
    const huge = new File([], 'huge.json');
    Object.defineProperty(huge, 'size', { value: 300 * 1024 * 1024 });
    expect(await w.openProblem(huge)).toContain('It has 300 MB, and a problem file can hold 256 MB');
    const gone = new File([], 'gone.json');
    gone.text = () => Promise.reject(new DOMException('gone', 'NotFoundError'));
    expect(await w.openProblem(gone)).toContain('couldn’t read gone.json');
    expect(w.problem.get()).toBe(mine);
    expect(w.previous.get()).toBeNull();
    const partly = JSON.stringify({ kind: 'skeletal-problem', version: 1, source: 'theirs', files: { 'a/b': '' } });
    expect(await w.openProblem(new File([partly], 'partly.json'))).toBe('Opened partly.json, but some of it was left out: 1 file.');
    expect(w.problem.get().source).toBe('theirs');
  });

  it('brings back the problem before a new one: once, with its tabs and verdicts', () => {
    const w = createWorkspace();
    expect(w.previous.get()).toBeNull();
    w.newProblem();
    expect(w.previous.get()).toBeNull();
    w.edit({ source: 'mine' });
    w.newFile();
    w.runCases('all');
    fake.runs[0]!.emit(compiled(true));
    fake.runs[0]!.emit(finished);
    const [mine, tabs, run] = [w.problem.get(), w.tabs.get(), w.run.get()];
    w.newProblem();
    w.newProblem();
    expect(w.problem.get().source).not.toBe('mine');
    expect(w.hasWork()).toBe(false);
    expect(w.wouldLoseWork()).toBe(true);
    const before = w.generation.get();
    w.bringBackPrevious();
    expect([w.problem.get(), w.tabs.get(), w.run.get()]).toEqual([mine, tabs, run]);
    expect(w.generation.get()).toBe(before + 1);
    expect(w.previous.get()).toBeNull();
    w.bringBackPrevious();
    expect(w.problem.get()).toBe(mine);
  });

  it('brings a problem back without verdicts when a run was cut short, and keeps only the last one', () => {
    const w = createWorkspace();
    w.edit({ source: 'first' });
    w.newProblem();
    w.edit({ source: 'second' });
    w.runCases('all');
    w.newProblem();
    expect(fake.runs[0]!.cancelled).toBe(true);
    w.bringBackPrevious();
    expect(w.problem.get().source).toBe('second');
    expect(w.run.get().phase).toBe('idle');
    expect(w.previous.get()).toBeNull();
  });

  it('imports a problem as a new one, or around the code that is already there', () => {
    const statement = { name: 'A. Sum', url: 'https://codeforces.com/contest/1/problem/A', timeLimitMs: 1000, memoryLimitMb: 512, checker: null, eps: null, ioFiles: [], samples: [{ input: '1 2', expected: '3' }] };
    const w = createWorkspace();
    expect([w.hasCode(), w.hasDetails()]).toEqual([false, false]);
    expect(w.importProblem(statement)).toEqual([]);
    expect(w.problem.get()).toMatchObject({ name: 'A. Sum', url: statement.url, timeLimitMs: 1000, source: defaultTemplate(4), std: 'c++23', tests: [{ input: '1 2', expected: '3' }] });
    expect(w.previous.get()).toBeNull();
    expect([w.hasCode(), w.hasDetails(), w.hasWork()]).toEqual([false, true, true]);

    w.edit({ source: 'int main() {}', std: 'c++20', checker: 'exact' });
    w.newFile();
    w.runCases('all');
    w.importProblem({ ...statement, name: 'B. Next', timeLimitMs: null }, true);
    expect(fake.runs.at(-1)?.cancelled).toBe(true);
    expect(w.problem.get()).toMatchObject({ name: 'B. Next', timeLimitMs: 2000, source: 'int main() {}', std: 'c++20', checker: 'tokens', files: { in1: '' } });

    w.importProblem({ ...statement, samples: [] });
    expect(w.problem.get()).toMatchObject({ source: defaultTemplate(4), std: 'c++23', files: {}, tests: [{ input: '', expected: '' }] });
    w.bringBackPrevious();
    expect(w.problem.get()).toMatchObject({ name: 'B. Next', source: 'int main() {}' });
  });

  it('keeps the earlier work when the wrong file is opened first', async () => {
    const file = (source: string) => new File([JSON.stringify({ kind: 'skeletal-problem', version: 1, source })], `${source}.json`);
    const w = createWorkspace();
    w.edit({ source: 'mine' });
    await w.openProblem(file('wrong'));
    await w.openProblem(file('right'));
    expect(w.previous.get()?.problem.source).toBe('mine');
    w.edit({ name: 'changed since' });
    await w.openProblem(file('other'));
    expect(w.previous.get()?.problem.source).toBe('right');
    w.bringBackPrevious();
    await w.openProblem(file('wrong'));
    w.bringBackPrevious();
    w.newProblem();
    expect(w.previous.get()?.problem.source).toBe('right');
  });

  it('checks the code as it changes, holds off during a run, and keeps marks only for the current code', () => {
    const w = createWorkspace();
    const error = { line: 2, column: 1, severity: 'error' as const, message: 'expected expression' };
    expect(fake.live.calls).toEqual(['enable true']);
    w.edit({ source: 'int x = ;' });
    w.updateCase(w.problem.get().tests[0]!.id, { input: '1' });
    w.edit({ std: 'c++20' });
    expect(fake.live.calls.slice(1)).toEqual(['edited int x = ; c++23', 'edited int x = ; c++20']);
    fake.live.report({ source: 'int x = ;', std: 'c++23', files: {}, diagnostics: [error] });
    expect(w.diagnostics.get()).toEqual([]);
    fake.live.report({ source: 'int x = ;', std: 'c++20', files: {}, diagnostics: [error] });
    expect(w.diagnostics.get()).toEqual([error]);

    fake.live.calls = [];
    w.runCases('all');
    fake.runs[0]!.emit({ ...compiled(true), result: { ...(compiled(true) as { result: CompileResult }).result, diagnostics: [] } });
    fake.runs[0]!.emit(finished);
    expect(fake.live.calls).toEqual(['hold true', 'known int x = ; c++20', 'hold false']);
    expect(w.diagnostics.get()).toEqual([]);

    fake.live.calls = [];
    w.runCases('all');
    w.edit({ source: 'int y;' });
    fake.runs[1]!.emit({ ...compiled(false), result: { ...(compiled(false) as { result: CompileResult }).result, diagnostics: [error] } });
    expect(w.diagnostics.get()).toEqual([]);
    expect(fake.live.calls).not.toContain('known int x = ; c++20');

    w.updatePrefs({ squiggles: false });
    expect(fake.live.calls.at(-1)).toBe('enable false');
    w.newProblem();
    expect(w.diagnostics.get()).toEqual([]);
  });

  it('checks again when a file that main.cpp includes changes, but not for other files', () => {
    const w = createWorkspace();
    const error = { file: 'in1', line: 2, column: 1, severity: 'error' as const, message: 'expected expression' };
    w.updatePrefs({ clangd: true });
    w.edit({ source: '#include "in1"' });
    fake.live.calls = [];
    w.newFile();
    w.write('in1', 'int a;');
    w.newFile();
    w.write('in2', 'not included');
    expect(fake.live.calls).toEqual(['edited #include "in1" c++23 in1', 'edited #include "in1" c++23 in1']);
    expect(fake.clangd[0]!.calls).toEqual(['change #include "in1"', 'change #include "in1" ', 'change #include "in1" int a;']);
    fake.live.report({ source: '#include "in1"', std: 'c++23', files: { in1: 'int b;' }, diagnostics: [error] });
    expect(w.diagnostics.get()).toEqual([]);
    fake.live.report({ source: '#include "in1"', std: 'c++23', files: { in1: 'int a;' }, diagnostics: [error] });
    expect(w.diagnostics.get()).toEqual([error]);
    w.jumpTo(2, 'in1');
    expect([w.tabs.get().active, w.editor.get().reveal]).toEqual(['in1', { line: 2 }]);
    w.deleteFile('in1');
    w.jumpTo(2, 'in1');
    expect(w.tabs.get().active).not.toBe('in1');
  });

  it('stress tests: shows progress, turns a failing input into a case and runs it, and stops on request', () => {
    const w = createWorkspace();
    w.layout.set({ ...w.layout.get(), right: { ...w.layout.get().right, open: false } });
    w.edit({ files: STRESS_FILES });
    w.stressTest();
    expect(isVisible(w.layout.get(), 'cases')).toBe(true);
    expect(w.stress.get().phase).toBe('compiling');
    expect(fake.live.calls).toContain('hold true');
    fake.stresses[0]!.emit({ type: 'progress', runs: 7 });
    expect(w.stress.get()).toMatchObject({ phase: 'running', runs: 7 });
    fake.stresses[0]!.emit({ type: 'found', run: 8, input: '3\n1 2 3\n', expected: '6\n', verdict: 'WA', reason: 'expected 6, found 5' });
    expect(w.problem.get().tests.at(-1)).toMatchObject({ input: '3\n1 2 3\n', expected: '6\n' });
    expect(w.stress.get().message).toBe('Stress run 8: Wrong answer: expected 6, found 5. Its input is now Case 2, with brute.cpp’s output as expected.');
    expect(fake.runs.at(-1)!.tests).toEqual([w.problem.get().tests[1]!.id]);

    w.stressTest();
    fake.stresses[1]!.emit({ type: 'progress', runs: 2 });
    w.stop();
    expect(fake.stresses[1]!.cancelled).toBe(true);
    expect(w.stress.get()).toMatchObject({ phase: 'done', message: 'Stopped after 2 matching runs' });
    fake.stresses[1]!.emit({ type: 'passed', runs: 2, ms: 10 });
    expect(w.stress.get().message).toBe('Stopped after 2 matching runs');

    w.stressTest();
    w.runCases('all');
    expect(fake.stresses[2]!.cancelled).toBe(true);
  });

  it('makes the files a stress test needs, without touching one that is there', () => {
    const w = createWorkspace();
    w.updatePrefs({ tabSize: 2 });
    w.stressTest();
    expect(fake.stresses).toHaveLength(0);
    expect(Object.keys(w.problem.get().files)).toEqual(['gen.cpp', 'brute.cpp']);
    expect(w.problem.get().files['gen.cpp']).toContain('\n  mt19937 rng(atoi(argv[1]));\n');
    expect(w.tabs.get().active).toBe('gen.cpp');
    expect(w.stress.get()).toMatchObject({
      phase: 'done', message: 'Made gen.cpp and brute.cpp. Let gen.cpp print a random input. Let brute.cpp solve the problem slowly but surely. Then press Stress test again.',
    });

    w.edit({ files: { 'gen.cpp': 'mine' } });
    expect(w.makeFiles(['gen.cpp'])).toBe(true);
    expect(w.problem.get().files).toEqual({ 'gen.cpp': 'mine' });
    w.stressTest();
    expect(w.problem.get().files).toEqual({ 'gen.cpp': 'mine', 'brute.cpp': expect.stringContaining('cin >> n;') });
    expect(w.stress.get().message).toBe('Made brute.cpp. Let brute.cpp solve the problem slowly but surely. Then press Stress test again.');
    w.stressTest();
    expect(fake.stresses).toHaveLength(1);
  });

  it('makes no files when there is no room for them', () => {
    const w = createWorkspace();
    const files = Object.fromEntries(Array.from({ length: 49 }, (_, i) => [`in${i}`, '']));
    w.edit({ files });
    w.stressTest();
    expect(w.problem.get().files).toEqual(files);
    expect(w.stress.get().message).toBe('A stress test needs gen.cpp and brute.cpp, but a problem can have at most 50 files. Delete one first.');
    expect(w.makeFiles(['checker.cpp'])).toBe(true);
    expect(w.tabs.get().active).toBe('checker.cpp');
    expect(w.makeFiles(['interactor.cpp'])).toBe(false);
  });

  it('keeps a failing stress input in a file when the cases are full', () => {
    const w = createWorkspace();
    while (w.problem.get().tests.length < 20) w.addCase();
    w.edit({ files: STRESS_FILES });
    w.stressTest();
    fake.stresses[0]!.emit({ type: 'found', run: 1, input: 'boom', expected: null, verdict: 'IE', reason: 'brute.cpp: crashed' });
    expect(w.problem.get().files['stress-in']).toBe('boom');
    expect(w.tabs.get().active).toBe('stress-in');
    expect(w.stress.get().message).toBe('Stress run 1: brute.cpp: crashed. Test cases is full, so its input is in the file stress-in.');
    expect(fake.runs).toHaveLength(0);
  });

  it('runs clangd when it is turned on, and lets it take over the marks once it is ready', async () => {
    const w = createWorkspace();
    const range = { start: { line: 1, character: 4 }, end: { line: 1, character: 6 } };
    expect(fake.clangd).toHaveLength(0);
    expect(await w.language.hover(1, 1)).toBeNull();
    w.edit({ source: 'int a;' });
    w.updatePrefs({ clangd: true });
    expect(fake.clangd).toHaveLength(1);
    expect(fake.clangd[0]).toMatchObject({ std: 'c++23', source: 'int a;' });
    expect(w.intelligence.get()).toEqual({ state: 'loading', message: null });
    expect(await w.language.hover(1, 1)).toBeNull();

    w.edit({ source: 'int b;' });
    w.edit({ std: 'c++20' });
    expect(fake.clangd[0]!.calls).toEqual(['change int b;', 'standard c++20']);
    fake.clangd[0]!.on.diagnostics(1, [{ range, severity: 1, message: 'old' }]);
    expect(w.intelligence.get().state).toBe('loading');
    fake.live.calls = [];
    fake.clangd[0]!.on.diagnostics(2, [{ range, severity: 1, message: 'bad' }]);
    expect(w.intelligence.get().state).toBe('ready');
    expect(w.diagnostics.get()).toEqual([{ line: 2, column: 5, endLine: 2, endColumn: 7, severity: 'error', message: 'bad' }]);
    expect(fake.live.calls).toContain('enable false');

    expect(await w.language.completion(3, 4, '.')).toEqual({ asked: 'completion 3:4 .' });
    expect(await w.language.signatureHelp(3, 4)).toEqual({ asked: 'signatureHelp' });
    expect(await w.language.definition(3, 4)).toBeNull();

    w.runCases('all');
    w.edit({ source: 'int c;' });
    w.edit({ source: 'int d;' });
    expect(fake.clangd[0]!.calls.at(-1)).toBe('standard c++20');
    expect(await w.language.hover(1, 1)).toBeNull();
    fake.runs[0]!.emit({ ...compiled(false), result: { ...(compiled(false) as { result: CompileResult }).result, diagnostics: [] } });
    expect(w.diagnostics.get()).toHaveLength(1);
    fake.runs[0]!.emit(finished);
    expect(fake.clangd[0]!.calls.at(-1)).toBe('change int d;');
    expect(await w.language.hover(1, 1)).toEqual({ asked: 'hover' });

    fake.clangd[0]!.on.diagnostics(fake.clangd[0]!.version, []);
    fake.clangd[0]!.on.failed('out of memory');
    expect(w.intelligence.get()).toEqual({ state: 'failed', message: 'out of memory' });
    expect(fake.live.calls.at(-1)).toBe('enable true');
    expect(fake.clangd).toHaveLength(1);

    w.updatePrefs({ clangd: false });
    expect(w.intelligence.get().state).toBe('off');
    w.updatePrefs({ clangd: true });
    expect(fake.clangd).toHaveLength(2);
    w.updatePrefs({ clangd: false });
    expect(fake.clangd[1]!.stopped).toBe(true);
  });

  it('lets the terminal read and write the problem', () => {
    const w = createWorkspace();
    w.terminal.setFile('out1', '5\n');
    w.terminal.openFile('out1');
    expect([w.terminal.source(), w.terminal.files()]).toEqual([defaultTemplate(4), { out1: '5\n' }]);
    expect(w.tabs.get().active).toBe('out1');
    expect(Object.keys(w.terminal).sort()).toEqual(['compileCommand', 'files', 'openFile', 'setFile', 'source']);
  });

  it('gives the terminal the compile command last set in Settings', () => {
    const w = createWorkspace();
    expect(w.terminal.compileCommand()).toContain('-Wshadow');
    w.updatePrefs({ compileCommand: 'g++ main.cpp\n-o main' });
    expect(w.terminal.compileCommand()).toBe('g++ main.cpp -o main');
  });

  it('knows when leaving the page would lose work', () => {
    const w = createWorkspace();
    expect(w.hasWork()).toBe(false);
    w.updatePrefs({ tabSize: 2, template: 'int main() {}\n' });
    w.addCase();
    w.edit({ timeLimitMs: 1000 });
    expect(w.hasWork()).toBe(false);
    for (const work of [
      () => w.edit({ source: 'int main() { return 1; }\n' }),
      () => w.edit({ name: 'A. Watermelon' }),
      () => w.updateCase(w.problem.get().tests[0]!.id, { input: '8' }),
      () => w.newFile(),
    ]) {
      work();
      expect(w.hasWork()).toBe(true);
      w.newProblem();
      expect(w.hasWork()).toBe(false);
    }
  });
});
