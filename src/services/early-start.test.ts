import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { freshProblem } from '../core/problem';
import { startEarly } from './early-start';

const fake = vi.hoisted(() => ({ compiled: [] as string[], loaded: false }));

vi.mock('./compiler', () => ({
  isLoaded: () => fake.loaded,
  filesFor: (std: string) => ['compiler.bin', 'resources.bin', `${std}.bin`],
  compile: (source: string) => {
    fake.compiled.push(source);
    return { result: Promise.resolve(null), cancel: () => {} };
  },
}));

const problem = freshProblem('int main() {}\n');
let asked: [string, RequestInit | undefined][] = [];
let cached = (_file: string) => true;
let page: EventTarget & { visibilityState: string };

beforeEach(() => {
  asked = [];
  cached = () => true;
  fake.compiled = [];
  fake.loaded = false;
  page = Object.assign(new EventTarget(), { visibilityState: 'visible' });
  vi.stubGlobal('document', page);
  vi.stubGlobal('window', { requestIdleCallback: true });
  vi.stubGlobal('requestIdleCallback', (run: () => void) => setTimeout(run));
  vi.stubGlobal('fetch', async (file: string, init?: RequestInit) => {
    asked.push([file, init]);
    if (!cached(file)) throw new TypeError('Failed to fetch');
    return new Response('x');
  });
});

afterEach(() => vi.unstubAllGlobals());

describe('starting the compiler early', () => {
  it('builds the code that is open, if the browser already has the compiler', async () => {
    await startEarly(() => problem);
    expect(fake.compiled).toEqual([problem.source]);
    expect(asked.map(([file]) => file)).toEqual(['compiler.bin', 'resources.bin', `${problem.std}.bin`]);
  });

  it('downloads nothing, and stops asking at the first file that is missing', async () => {
    cached = (file) => !file.includes('resources');
    await startEarly(() => problem);
    expect(fake.compiled).toEqual([]);
    expect(asked.map(([, init]) => init)).toEqual(Array(2).fill({ cache: 'only-if-cached', mode: 'same-origin' }));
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
