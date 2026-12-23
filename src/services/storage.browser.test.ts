import { describe, expect, it } from 'vitest';
import { freshProblem, type Problem } from '../core/problem';
import { restoreProblem, toSaved } from '../core/saved-problem';
import { claimWriter, createSaver, loadSavedWorkspace, LOCAL_KEYS, writeLocal } from './storage';

const problem = (source: string): Problem => ({ ...freshProblem(source), name: 'Storage', tests: [{ id: 'a', input: '1 2', expected: '3' }] });

const waitForStatus = (expected: string) => {
  let resolve: (status: string) => void = () => {};
  const seen = new Promise<string>((r) => { resolve = r; });
  return { seen, onStatus: (status: string) => { if (status === expected) resolve(status); } };
};

describe('saving in this browser’s IndexedDB', () => {
  it('saves a problem and loads it back after the page is gone', async () => {
    const { seen, onStatus } = waitForStatus('saved');
    const saver = createSaver(true, onStatus);
    saver.schedule(problem('int main() { return 1; }'));
    saver.flush();
    await seen;
    const loaded = await loadSavedWorkspace();
    expect(loaded.available).toBe(true);
    expect(loaded.fromBackup).toBe(false);
    expect(restoreProblem(loaded.saved, freshProblem(''))?.source).toBe('int main() { return 1; }');
  });

  it('prefers the newer copy that was kept in localStorage when the tab closed before saving', async () => {
    const { seen, onStatus } = waitForStatus('saved');
    const saver = createSaver(true, onStatus);
    saver.schedule(problem('older'));
    saver.flush();
    await seen;
    writeLocal(LOCAL_KEYS.unsaved, toSaved(problem('newer'), Date.now() + 60_000));
    const loaded = await loadSavedWorkspace();
    expect(loaded.fromBackup).toBe(true);
    expect(restoreProblem(loaded.saved, freshProblem(''))?.source).toBe('newer');
  });

  it('lets one tab save at a time, until another takes over', async () => {
    const first: boolean[] = [];
    const second: boolean[] = [];
    claimWriter((on) => first.push(on));
    await expect.poll(() => first).toEqual([true]);
    claimWriter((on) => second.push(on));
    await expect.poll(() => second).toEqual([false]);
    claimWriter((on) => second.push(on), true);
    await expect.poll(() => second).toEqual([false, true]);
    await expect.poll(() => first).toEqual([true, false]);
  });

  it('saves nothing while another tab is the one saving', async () => {
    const statuses: string[] = [];
    const saver = createSaver(true, (s) => statuses.push(s));
    saver.setWriter(false);
    saver.schedule(problem('ignored'));
    saver.flush();
    saver.hide();
    await new Promise((resolve) => setTimeout(resolve, 400));
    expect(statuses).toEqual([]);
  });
});
