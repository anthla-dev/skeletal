import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { caseTab } from '../core/case-text';
import { VIEWS, defaultLayout, isVisible, moveView } from '../core/layout';
import { LIMITS } from '../core/limits';
import { defaultTemplate, startPosition } from '../core/prefs';
import type { Problem } from '../core/problem';
import type { CompileResult, RunEvent } from '../core/run';
import type { HelpEvent } from '../engine/contract';
import { createWorkspace } from './workspace';

const fake = vi.hoisted(() => ({
  runs: [] as { tests: string[]; emit: (event: RunEvent) => void; cancelled: boolean }[],
  downloads: [] as { name: string; contents: Blob }[],
  help: { calls: [] as string[], tell: (_event: HelpEvent) => {} },
}));

vi.mock('../engine/page.js', () => {
  const helpWith = (call: string) => {
    if (fake.help.calls.at(-1) !== call) fake.help.calls.push(call);
  };
  const said = ({ source, std, files }: Problem) => [source, std, ...Object.entries(files).flat()].join(' ');
  return {
    startRun: (problem: Problem, emit: (event: RunEvent) => void) => {
      const run = { tests: problem.tests.map((t) => t.id), emit, cancelled: false };
      fake.runs.push(run);
      return { cancel: () => { run.cancelled = true; } };
    },
    CodeHelp: class {
      constructor(problem: Problem, tell: (event: HelpEvent) => void) {
        fake.help.tell = tell;
        helpWith(`starts with ${said(problem)}`);
      }
      follow = (clangd: boolean, squiggles: boolean) => helpWith(`follow ${clangd} ${squiggles}`);
      edited = (problem: Problem) => helpWith(`edited ${said(problem)}`);
      hold = (isHeld: boolean) => helpWith(`hold ${isHeld}`);
      built = (problem: Problem, found: string) => helpWith(`built ${said(problem)} ${found}`);
    },
  };
});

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

function withEveryPanel() {
  const w = createWorkspace();
  for (const view of VIEWS) w.setViewEnabled(view, true);
  w.resetLayout();
  return w;
}

beforeEach(() => {
  fake.runs = [];
  fake.downloads = [];
  fake.help.calls = [];
  vi.stubGlobal('window', { innerWidth: WIDTH });
});

afterEach(() => {
  vi.unstubAllGlobals();
});

describe('workspace', () => {
  it('starts a fresh problem from the template with the cursor on its blank line', () => {
    const w = createWorkspace();
    expect(w.problem.get().source).toBe(defaultTemplate(2));
    expect(w.editor.get().reveal).toEqual(startPosition(defaultTemplate(2)));
  });

  it('starts with the terminal as the only panel, and shows the others where they belong once they are turned on', () => {
    const w = createWorkspace();
    expect(w.views.get()).toEqual({ files: false, cases: false, output: false, terminal: true });
    expect([w.layout.get().left.views, w.layout.get().right.views, w.layout.get().bottom.views]).toEqual([[], [], ['terminal']]);
    expect(isVisible(w.layout.get(), 'terminal')).toBe(true);
    w.runCases('all');
    expect(fake.runs).toHaveLength(0);
    for (const view of ['files', 'cases', 'output'] as const) {
      w.setViewEnabled(view, true);
      expect(isVisible(w.layout.get(), view)).toBe(true);
    }
    expect([w.layout.get().left.views, w.layout.get().right.views, w.layout.get().bottom.views]).toEqual([['files'], ['cases'], ['terminal', 'output']]);
    w.resetLayout();
    expect(w.layout.get()).toEqual(defaultLayout(WIDTH));
    w.runCases('all');
    expect(fake.runs).toHaveLength(1);
  });

  it('runs the cases, shows Test cases, and shows Output when the build fails', () => {
    const w = withEveryPanel();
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
    const w = withEveryPanel();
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
    const w = withEveryPanel();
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
    const w = withEveryPanel();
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

  it('resets the layout around the switches, and resets the panels to the ones it starts with, which stops a run', () => {
    const w = withEveryPanel();
    const start = createWorkspace();
    w.runCases('all');
    w.setViewEnabled('terminal', false);
    w.layout.set(moveView(w.layout.get(), 'output', 'left'));
    w.resetLayout();
    expect(w.layout.get().bottom.views).toEqual(['output']);
    expect(w.views.get().terminal).toBe(false);
    expect(fake.runs[0]!.cancelled).toBe(false);
    w.resetPanels();
    expect(fake.runs[0]!.cancelled).toBe(true);
    expect(w.views.get()).toEqual(start.views.get());
    expect(w.layout.get()).toEqual(start.layout.get());
  });

  it('starts a new problem: stops the run, clears results and tabs, and tells the terminal', () => {
    const w = withEveryPanel();
    w.edit({ name: 'Old', source: 'int main() {}\n' });
    w.newFile();
    w.runCases('all');
    w.newProblem();
    expect(fake.runs[0]!.cancelled).toBe(true);
    expect(w.run.get().phase).toBe('idle');
    expect([w.problem.get().name, w.problem.get().source, w.problem.get().files]).toEqual(['', defaultTemplate(2), {}]);
    expect(w.tabs.get()).toEqual({ open: [], active: 'main.cpp' });
    expect(w.generation.get()).toBe(1);
    expect(w.editor.get().reveal).toEqual(startPosition(defaultTemplate(2)));
    fake.runs[0]!.emit(compiled(true));
    expect(w.run.get().compile).toBeNull();
  });

  it('recovers from an error in the page: keeps the work and the settings, and clears what may have caused it', () => {
    const w = withEveryPanel();
    w.edit({ source: 'int main() {}', name: 'A. Broken' });
    w.newFile();
    w.updatePrefs({ fontSize: 20 });
    w.setViewEnabled('files', false);
    w.layout.update((l) => moveView(l, 'cases', 'bottom'));
    w.runCases('all');
    const kept = w.problem.get();
    w.recover();
    expect(w.problem.get()).toBe(kept);
    expect(w.prefs.get().fontSize).toBe(20);
    expect(w.views.get().files).toBe(false);
    expect(w.run.get()).toEqual({ phase: 'idle', caseIds: [], cases: {}, compile: null, summary: null, error: null });
    expect(fake.runs.at(-1)?.cancelled).toBe(true);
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
    const w = withEveryPanel();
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

  it('keeps the scopes around the cursor the same object while nothing changes', () => {
    const w = createWorkspace();
    const scope = { kind: 'function' as const, name: 'main' };
    w.setScopes([scope]);
    const first = w.scopes.get();
    w.setScopes([{ ...scope }]);
    expect(w.scopes.get()).toBe(first);
    w.setScopes([{ kind: 'type', name: 'Seg' }]);
    expect(w.scopes.get()).toEqual([{ kind: 'type', name: 'Seg' }]);
  });

  it('copies a case’s output into its expected output only once it has run', () => {
    const w = withEveryPanel();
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
    w.updatePrefs({ tabSize: 4 });
    expect(w.problem.get().source).toBe(defaultTemplate(4));
    expect(w.editor.get().reveal).toEqual(startPosition(defaultTemplate(4)));
    w.edit({ source: 'mine' });
    w.updatePrefs({ tabSize: 2 });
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
    expect(await w.openProblem(new File(['int main() {}'], 'main.cpp'))).toBe('Skeletal can’t open main.cpp. It isn’t a problem downloaded from Skeletal.');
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
    const w = withEveryPanel();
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
    const w = withEveryPanel();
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
    const statement = { name: 'A. Sum', timeLimitMs: 1000, memoryLimitMb: 512, checker: null, eps: null, ioFiles: [], samples: [{ input: '1 2', expected: '3' }] };
    const w = withEveryPanel();
    expect([w.hasCode(), w.hasDetails()]).toEqual([false, false]);
    expect(w.importProblem(statement)).toEqual([]);
    expect(w.problem.get()).toMatchObject({ name: 'A. Sum', timeLimitMs: 1000, source: defaultTemplate(2), std: 'c++23', tests: [{ input: '1 2', expected: '3' }] });
    expect(w.previous.get()).toBeNull();
    expect([w.hasCode(), w.hasDetails(), w.hasWork()]).toEqual([false, true, true]);

    w.edit({ source: 'int main() {}', std: 'c++20', checker: 'exact' });
    w.newFile();
    w.runCases('all');
    w.importProblem({ ...statement, name: 'B. Next', timeLimitMs: null }, true);
    expect(fake.runs.at(-1)?.cancelled).toBe(true);
    expect(w.problem.get()).toMatchObject({ name: 'B. Next', timeLimitMs: 2000, source: 'int main() {}', std: 'c++20', checker: 'tokens', files: { in1: '' } });

    w.importProblem({ ...statement, samples: [] });
    expect(w.problem.get()).toMatchObject({ source: defaultTemplate(2), std: 'c++23', files: {}, tests: [{ input: '', expected: '' }] });
    w.bringBackPrevious();
    expect(w.problem.get()).toMatchObject({ name: 'B. Next', source: 'int main() {}' });
  });

  it('turns on Test cases for an imported problem, and leaves the panel as it is when it was on already', () => {
    const statement = { name: 'A. Sum', timeLimitMs: null, memoryLimitMb: null, checker: null, eps: null, ioFiles: [], samples: [{ input: '1 2', expected: '3' }] };
    const w = createWorkspace();
    w.importProblem(statement);
    expect(w.views.get()).toEqual({ files: false, cases: true, output: false, terminal: true });
    expect([isVisible(w.layout.get(), 'cases'), isVisible(w.layout.get(), 'terminal')]).toEqual([true, true]);
    expect(fake.runs).toHaveLength(0);
    w.layout.set({ ...w.layout.get(), right: { ...w.layout.get().right, open: false } });
    w.importProblem(statement);
    expect(isVisible(w.layout.get(), 'cases')).toBe(false);
    expect(w.views.get().cases).toBe(true);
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

  it('tells code help what changes, and shows what it finds', () => {
    const w = createWorkspace();
    const error = { line: 2, column: 1, severity: 'error' as const, message: 'expected expression' };
    expect(fake.help.calls).toEqual([`starts with ${defaultTemplate(2)} c++23`, 'follow false true']);
    fake.help.calls = [];
    w.edit({ source: 'int x = ;' });
    w.updateCase(w.problem.get().tests[0]!.id, { input: '1' });
    w.edit({ std: 'c++20' });
    w.newFile();
    w.write('in1', 'int a;');
    expect(fake.help.calls).toEqual(['edited int x = ; c++23', 'edited int x = ; c++20', 'edited int x = ; c++20 in1 ', 'edited int x = ; c++20 in1 int a;']);
    fake.help.tell({ diagnostics: [error] });
    expect(w.diagnostics.get()).toEqual([error]);
    w.updatePrefs({ clangd: true, squiggles: false });
    expect(fake.help.calls.at(-1)).toBe('follow true false');
    fake.help.tell({ intelligence: { state: 'failed', message: 'out of memory' } });
    expect(w.intelligence.get()).toEqual({ state: 'failed', message: 'out of memory' });
    w.newProblem();
    expect(w.diagnostics.get()).toEqual([]);
  });

  it('lets code help rest during a run, and gives it what the compiler said', () => {
    const w = withEveryPanel();
    const result = { ok: false, cached: false, timeMs: 100, output: '', reason: null, diagnostics: [{ line: 2, column: 1, severity: 'error' as const, message: 'no' }] };
    w.edit({ source: 'int x = ;' });
    fake.help.calls = [];
    w.runCases('all');
    w.edit({ source: 'int y;' });
    fake.runs[0]!.emit({ type: 'compiled', result });
    fake.runs[0]!.emit(finished);
    w.runCases('all');
    fake.runs[1]!.emit({ type: 'compiled', result: { ...result, reason: 'the compiler worker crashed' } });
    expect(fake.help.calls).toEqual([
      'hold true', 'edited int y; c++23', `built int x = ; c++23 ${JSON.stringify(result.diagnostics)}`, 'hold true', 'hold false', 'hold true',
    ]);
  });

  it('jumps to a line of a file only while that file is there', () => {
    const w = createWorkspace();
    w.newFile();
    w.openFile('main.cpp');
    w.jumpTo(2, 'in1');
    expect([w.tabs.get().active, w.editor.get().reveal]).toEqual(['in1', { line: 2 }]);
    w.deleteFile('in1');
    w.jumpTo(2, 'in1');
    expect(w.tabs.get().active).not.toBe('in1');
  });

  it('makes an example of a file that the problem needs, without touching one that is there', () => {
    const w = createWorkspace();
    expect(w.makeFiles(['interactor.cpp'])).toBe(true);
    expect(w.problem.get().files['interactor.cpp']).toContain('\n  ifstream input("input.txt");\n');
    expect(w.tabs.get().active).toBe('interactor.cpp');
    w.edit({ files: { 'checker.cpp': 'mine' } });
    expect(w.makeFiles(['checker.cpp'])).toBe(true);
    expect(w.problem.get().files).toEqual({ 'checker.cpp': 'mine' });
  });

  it('makes no files when there is no room for them', () => {
    const w = createWorkspace();
    const files = Object.fromEntries(Array.from({ length: 49 }, (_, i) => [`in${i}`, '']));
    w.edit({ files });
    expect(w.makeFiles(['checker.cpp'])).toBe(true);
    expect(w.tabs.get().active).toBe('checker.cpp');
    expect(w.makeFiles(['interactor.cpp'])).toBe(false);
  });

  it('lets the terminal read and write the problem', () => {
    const w = createWorkspace();
    w.terminal.setFile('out1', '5\n');
    w.terminal.openFile('out1');
    expect([w.terminal.source(), w.terminal.fileNames(), w.terminal.file('out1'), w.terminal.file('toString')]).toEqual([defaultTemplate(2), ['out1'], '5\n', undefined]);
    expect(w.tabs.get().active).toBe('out1');
    expect([w.terminal.allowsName('a b'), w.terminal.isCode('a.cpp'), w.terminal.roomFor('out1')]).toEqual([false, true, LIMITS.fileChars]);
    w.terminal.removeFile('out1');
    expect(w.terminal.fileNames()).toEqual([]);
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
    w.updatePrefs({ tabSize: 4, template: 'int main() {}\n' });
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
