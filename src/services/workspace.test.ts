import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { defaultLayout, isVisible, moveView } from '../core/layout';
import { defaultTemplate, startPosition } from '../core/prefs';
import type { CompileResult, RunEvent } from '../core/run';
import { toSaved } from '../core/saved-problem';
import { freshProblem } from '../core/problem';
import { LOCAL_KEYS, type SavedWorkspace } from './storage';
import { createWorkspace } from './workspace';

const fake = vi.hoisted(() => ({
  local: new Map<string, unknown>(),
  writes: [] as { key: string; value: unknown }[],
  scheduled: 0,
  runs: [] as { tests: string[]; emit: (event: unknown) => void; cancelled: boolean }[],
  downloads: [] as { name: string; text: string }[],
  stresses: [] as { emit: (event: unknown) => void; cancelled: boolean }[],
  claims: [] as { onChange: (writer: boolean) => void; steal: boolean }[],
  clangd: [] as {
    std: string;
    source: string;
    calls: string[];
    version: number;
    stopped: boolean;
    on: { failed: (message: string) => void; diagnostics: (version: number, list: unknown[]) => void };
  }[],
  writer: [] as boolean[],
  latest: undefined as unknown,
  live: {
    calls: [] as string[],
    report: (_checked: { source: string; std: string; diagnostics: unknown[] }) => {},
  },
}));

vi.mock('./live-check', () => ({
  createLiveCheck: (report: typeof fake.live.report) => {
    fake.live.report = report;
    return {
      edited: (source: string, std: string) => fake.live.calls.push(`edited ${source} ${std}`),
      known: (source: string, std: string) => fake.live.calls.push(`known ${source} ${std}`),
      hold: (busy: boolean) => fake.live.calls.push(`hold ${busy}`),
      enable: (on: boolean) => fake.live.calls.push(`enable ${on}`),
    };
  },
}));

vi.mock('./storage', async (original) => ({
  ...(await original<typeof import('./storage')>()),
  readLocal: (key: string) => fake.local.get(key),
  writeLocal: (key: string, value: unknown) => {
    fake.local.set(key, structuredClone(value));
    fake.writes.push({ key, value });
  },
  createSaver: () => ({ schedule: () => { fake.scheduled++; }, flush: () => {}, hide: () => {}, setWriter: (on: boolean) => fake.writer.push(on) }),
  claimWriter: (onChange: (writer: boolean) => void, steal = false) => fake.claims.push({ onChange, steal }),
  loadSavedWorkspace: async () => ({ available: true, saved: fake.latest, fromBackup: false }),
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
  startClangd: (std: string, source: string, on: (typeof fake.clangd)[number]['on']) => {
    const c = { std, source, calls: [] as string[], version: 1, stopped: false, on };
    fake.clangd.push(c);
    return {
      version: () => c.version,
      change: (text: string) => { c.version++; c.calls.push(`change ${text}`); },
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
  downloadText: (name: string, text: string) => fake.downloads.push({ name, text }),
}));

vi.mock('./platform', () => ({ DEFAULT_FONT_SIZE: 14 }));

const WIDTH = 1280;
const NOTHING_SAVED: SavedWorkspace = { available: true, saved: undefined, fromBackup: false };

const compiled = (ok: boolean): RunEvent => ({
  type: 'compiled',
  result: { ok, cached: false, timeMs: 100, output: '', reason: null, diagnostics: [] } satisfies CompileResult,
});

const finished: RunEvent = { type: 'finished', summary: { verdict: 'AC', passed: 1, total: 1, maxTimeMs: 1, maxMemoryKb: 1, firstFailed: null } };

beforeEach(() => {
  fake.local.clear();
  fake.writes = [];
  fake.scheduled = 0;
  fake.runs = [];
  fake.downloads = [];
  fake.live.calls = [];
  fake.stresses = [];
  fake.claims = [];
  fake.clangd = [];
  fake.writer = [];
  fake.latest = undefined;
  vi.stubGlobal('window', { innerWidth: WIDTH, addEventListener: () => {} });
  vi.stubGlobal('document', { addEventListener: () => {}, visibilityState: 'visible' });
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('workspace', () => {
  it('starts a fresh problem from the template with the cursor on its blank line', () => {
    const w = createWorkspace(NOTHING_SAVED);
    expect(w.problem.get().source).toBe(defaultTemplate(4));
    expect(w.editor.get().reveal).toEqual(startPosition(defaultTemplate(4)));
    expect(w.layout.get()).toEqual(defaultLayout(WIDTH));
    expect(w.views.get()).toEqual({ files: true, cases: true, output: true, terminal: true });
  });

  it('restores the saved problem without moving the cursor, and saves a newer backup straight away', () => {
    const saved = toSaved({ ...freshProblem('int main() { return 0; }\n'), name: 'Saved' }, 1);
    const w = createWorkspace({ available: true, saved, fromBackup: false });
    expect([w.problem.get().name, w.editor.get().reveal]).toEqual(['Saved', null]);
    expect(fake.scheduled).toBe(0);
    createWorkspace({ available: true, saved, fromBackup: true });
    expect(fake.scheduled).toBe(1);
  });

  it('reads the saved settings, panel switches and layout, leaving turned-off panels out', () => {
    fake.local.set(LOCAL_KEYS.prefs, { tabSize: 2, fontSize: 99 });
    fake.local.set(LOCAL_KEYS.views, { terminal: false });
    fake.local.set(LOCAL_KEYS.layout, moveView(defaultLayout(WIDTH), 'terminal', 'right'));
    const w = createWorkspace(NOTHING_SAVED);
    expect(w.prefs.get()).toMatchObject({ tabSize: 2, fontSize: 14 });
    expect(w.problem.get().source).toBe(defaultTemplate(2));
    expect(w.layout.get().right.views).toEqual(['cases']);
    expect(w.layout.get().bottom.views).toEqual(['output']);
  });

  it('saves settings, panel switches, layout and tabs in the browser as they change', () => {
    const w = createWorkspace(NOTHING_SAVED);
    w.updatePrefs({ autocomplete: false });
    w.setViewEnabled('output', false);
    w.newFile();
    expect(fake.local.get(LOCAL_KEYS.prefs)).toMatchObject({ autocomplete: false });
    expect(fake.local.get(LOCAL_KEYS.views)).toEqual({ files: true, cases: true, output: false, terminal: true });
    expect((fake.local.get(LOCAL_KEYS.layout) as ReturnType<typeof defaultLayout>).bottom.views).toEqual(['terminal']);
    expect(fake.local.get(LOCAL_KEYS.tabs)).toEqual({ open: ['in1'], active: 'in1' });
    expect(fake.scheduled).toBeGreaterThan(0);
  });

  it('runs the cases, shows Test cases, and shows Output when the build fails', () => {
    const w = createWorkspace(NOTHING_SAVED);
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
    const w = createWorkspace(NOTHING_SAVED);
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
    const w = createWorkspace(NOTHING_SAVED);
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
    const w = createWorkspace(NOTHING_SAVED);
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
    const w = createWorkspace(NOTHING_SAVED);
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
    const w = createWorkspace(NOTHING_SAVED);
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

  it('adds, renames and deletes input files along with their tabs, and jumps to a line of main.cpp', () => {
    const w = createWorkspace(NOTHING_SAVED);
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
    const w = createWorkspace(NOTHING_SAVED);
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
    const w = createWorkspace(NOTHING_SAVED);
    const id = w.addCase();
    expect(w.problem.get().tests.map((t) => t.id)).toEqual([w.problem.get().tests[0]!.id, id]);
    w.runCases({ caseId: 'missing' });
    expect(fake.runs).toHaveLength(0);
    w.runCases({ caseId: id });
    expect(fake.runs[0]!.tests).toEqual([id]);
  });

  it('makes no more files than the limit allows', () => {
    const w = createWorkspace(NOTHING_SAVED);
    for (let i = 0; i < 60; i++) w.newFile();
    expect(Object.keys(w.problem.get().files)).toHaveLength(50);
  });

  it('keeps the cursor state, and its scopes, the same object while nothing changes', () => {
    const w = createWorkspace(NOTHING_SAVED);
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
    const w = createWorkspace(NOTHING_SAVED);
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
    const w = createWorkspace(NOTHING_SAVED);
    w.updatePrefs({ tabSize: 2 });
    expect(w.problem.get().source).toBe(defaultTemplate(2));
    expect(w.editor.get().reveal).toEqual(startPosition(defaultTemplate(2)));
    w.edit({ source: 'mine' });
    w.updatePrefs({ tabSize: 4 });
    expect(w.problem.get().source).toBe('mine');
  });

  it('downloads the code named after the problem', () => {
    const w = createWorkspace(NOTHING_SAVED);
    w.edit({ name: 'A. Watermelon', source: 'code' });
    w.download();
    expect(fake.downloads).toHaveLength(1);
    expect(fake.downloads[0]!.text).toBe('code');
    expect(fake.downloads[0]!.name).toMatch(/\.cpp$/);
  });

  it('checks the code as it changes, holds off during a run, and keeps marks only for the current code', () => {
    const w = createWorkspace(NOTHING_SAVED);
    const error = { line: 2, column: 1, severity: 'error' as const, message: 'expected expression' };
    expect(fake.live.calls).toEqual(['enable true']);
    w.edit({ source: 'int x = ;' });
    w.updateCase(w.problem.get().tests[0]!.id, { input: '1' });
    w.edit({ std: 'c++20' });
    expect(fake.live.calls.slice(1)).toEqual(['edited int x = ; c++23', 'edited int x = ; c++20']);
    fake.live.report({ source: 'int x = ;', std: 'c++23', diagnostics: [error] });
    expect(w.diagnostics.get()).toEqual([]);
    fake.live.report({ source: 'int x = ;', std: 'c++20', diagnostics: [error] });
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

  it('stress tests: shows progress, turns a failing input into a case and runs it, and stops on request', () => {
    const w = createWorkspace(NOTHING_SAVED);
    w.layout.set({ ...w.layout.get(), right: { ...w.layout.get().right, open: false } });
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

  it('keeps a failing stress input in a file when the cases are full', () => {
    const w = createWorkspace(NOTHING_SAVED);
    while (w.problem.get().tests.length < 20) w.addCase();
    w.stressTest();
    fake.stresses[0]!.emit({ type: 'found', run: 1, input: 'boom', expected: null, verdict: 'IE', reason: 'brute.cpp: crashed' });
    expect(w.problem.get().files['stress-in']).toBe('boom');
    expect(w.tabs.get().active).toBe('stress-in');
    expect(w.stress.get().message).toBe('Stress run 1: brute.cpp: crashed. Test cases is full, so its input is in the file stress-in.');
    expect(fake.runs).toHaveLength(0);
  });

  it('saves from one tab at a time, and loads what the other tab saved when this one takes over', async () => {
    const w = createWorkspace(NOTHING_SAVED);
    expect(fake.claims).toHaveLength(1);
    expect(fake.claims[0]!.steal).toBe(false);
    fake.claims[0]!.onChange(false);
    expect(w.saveStatus.get()).toBe('elsewhere');
    expect(fake.writer).toEqual([false]);
    w.edit({ source: 'mine' });
    w.runCases('all');
    fake.latest = toSaved({ ...freshProblem('theirs'), name: 'Theirs' }, 5);
    w.takeOver();
    expect(fake.claims[1]!.steal).toBe(true);
    fake.claims[1]!.onChange(true);
    await vi.waitFor(() => expect(w.problem.get().source).toBe('theirs'));
    expect(w.problem.get().name).toBe('Theirs');
    expect(w.saveStatus.get()).toBe('saved');
    expect(fake.writer).toEqual([false, true]);
    expect(fake.runs[0]!.cancelled).toBe(true);
    expect(w.generation.get()).toBe(1);
  });

  it('starts out unsaved and asks for no lock when the browser won’t store anything', () => {
    createWorkspace({ available: false, saved: undefined, fromBackup: false });
    expect(fake.claims).toHaveLength(0);
  });

  it('runs clangd when it is turned on, and lets it take over the marks once it is ready', async () => {
    const w = createWorkspace(NOTHING_SAVED);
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
    const w = createWorkspace(NOTHING_SAVED);
    w.terminal.setFile('out1', '5\n');
    w.terminal.openFile('out1');
    expect([w.terminal.source(), w.terminal.files()]).toEqual([defaultTemplate(4), { out1: '5\n' }]);
    expect(w.tabs.get().active).toBe('out1');
    expect(Object.keys(w.terminal).sort()).toEqual(['compileCommand', 'files', 'openFile', 'setFile', 'source']);
  });

  it('gives the terminal the compile command last saved in Settings', () => {
    fake.local.set(LOCAL_KEYS.prefs, { compileCommand: 'g++ main.cpp\n-o main' });
    const w = createWorkspace(NOTHING_SAVED);
    expect(w.terminal.compileCommand()).toBe('g++ main.cpp -o main');
    w.updatePrefs({ compileCommand: 'g++ -Wconversion main.cpp' });
    expect(w.terminal.compileCommand()).toBe('g++ -Wconversion main.cpp');
    expect(fake.local.get(LOCAL_KEYS.prefs)).toMatchObject({ compileCommand: 'g++ -Wconversion main.cpp' });
  });
});
