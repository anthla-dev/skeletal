import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { freshProblem } from '../core/problem';
import { startEarly } from './early-start';

const fake = vi.hoisted(() => ({ compiled: [] as string[], loaded: false }));

vi.mock('./compiler', () => ({
  isLoaded: () => fake.loaded,
  filesFor: ({ std }: { std: string }) => ['compiler', 'resources', std],
  compile: (source: string) => {
    fake.compiled.push(source);
    return { result: Promise.resolve(null), cancel: () => {} };
  },
}));

const problem = freshProblem('int main() {}\n');
let asked: string[] = [];
let missing: string | null = null;
let page: EventTarget & { visibilityState: string };

beforeEach(() => {
  asked = [];
  missing = null;
  fake.compiled = [];
  fake.loaded = false;
  page = Object.assign(new EventTarget(), { visibilityState: 'visible' });
  vi.stubGlobal('document', page);
  vi.stubGlobal('window', { requestIdleCallback: true });
  vi.stubGlobal('requestIdleCallback', (run: () => void) => setTimeout(run));
  vi.stubGlobal('caches', {
    open: async () => ({
      match: async (file: string) => {
        asked.push(file);
        return file === missing ? undefined : new Response('x');
      },
    }),
  });
});

afterEach(() => vi.unstubAllGlobals());

describe('starting the compiler early', () => {
  it('builds the code that is open, if the browser already has the compiler', async () => {
    await startEarly(() => problem);
    expect(fake.compiled).toEqual([problem.source]);
    expect(asked).toEqual(['compiler', 'resources', problem.std]);
  });

  it('does nothing if a file is missing, or if the browser keeps no files', async () => {
    missing = 'resources';
    await startEarly(() => problem);
    vi.stubGlobal('caches', { open: () => Promise.reject(new DOMException('no', 'SecurityError')) });
    await startEarly(() => problem);
    vi.stubGlobal('caches', undefined);
    await startEarly(() => problem);
    expect(fake.compiled).toEqual([]);
  });

  it('waits until the tab is looked at', async () => {
    page.visibilityState = 'hidden';
    const started = startEarly(() => problem);
    await new Promise((resolve) => setTimeout(resolve, 20));
    page.dispatchEvent(new Event('visibilitychange'));
    await new Promise((resolve) => setTimeout(resolve, 20));
    expect(asked).toEqual([]);
    page.visibilityState = 'visible';
    page.dispatchEvent(new Event('visibilitychange'));
    await started;
    expect(fake.compiled).toHaveLength(1);
  });

  it('leaves a compiler alone that has already started', async () => {
    fake.loaded = true;
    await startEarly(() => problem);
    expect(fake.compiled).toEqual([]);
  });
});
