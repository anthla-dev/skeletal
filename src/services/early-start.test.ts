import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { freshProblem } from '../core/problem';
import { startEarly } from './early-start';

const fake = vi.hoisted(() => ({ asked: [] as unknown[][], loaded: false }));

vi.mock('./compiler', () => ({
  isLoaded: () => fake.loaded,
  compile: (...asked: unknown[]) => {
    fake.asked.push(asked);
    return { result: Promise.resolve(null), cancel: () => {} };
  },
}));

const problem = freshProblem('int main() {}\n');
let page: EventTarget & { visibilityState: string };

const keeping = (has: () => Promise<boolean>) => vi.stubGlobal('caches', { has });

beforeEach(() => {
  fake.asked = [];
  fake.loaded = false;
  page = Object.assign(new EventTarget(), { visibilityState: 'visible' });
  vi.stubGlobal('document', page);
  vi.stubGlobal('window', { requestIdleCallback: true });
  vi.stubGlobal('requestIdleCallback', (run: () => void) => setTimeout(run));
  keeping(() => Promise.resolve(true));
});

afterEach(() => vi.unstubAllGlobals());

describe('starting the compiler early', () => {
  it('builds the code that is open, without downloading anything for it', async () => {
    await startEarly(() => problem);
    expect(fake.asked).toEqual([[problem, { onlyIfKept: true }]]);
  });

  it('does nothing before the first run, or if the browser keeps no files', async () => {
    keeping(() => Promise.resolve(false));
    await startEarly(() => problem);
    keeping(() => Promise.reject(new DOMException('no', 'SecurityError')));
    await startEarly(() => problem);
    vi.stubGlobal('caches', undefined);
    await startEarly(() => problem);
    expect(fake.asked).toEqual([]);
  });

  it('waits until the tab is looked at', async () => {
    page.visibilityState = 'hidden';
    const started = startEarly(() => problem);
    await new Promise((resolve) => setTimeout(resolve, 20));
    page.dispatchEvent(new Event('visibilitychange'));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(fake.asked).toEqual([]);
    page.visibilityState = 'visible';
    page.dispatchEvent(new Event('visibilitychange'));
    await started;
    expect(fake.asked).toHaveLength(1);
  });

  it('leaves a compiler alone that has already started', async () => {
    fake.loaded = true;
    await startEarly(() => problem);
    expect(fake.asked).toEqual([]);
  });
});
