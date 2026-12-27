import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import type { Files } from '../core/files';
import { LIMITS } from '../core/limits';
import type { Standard } from '../core/problem';
import { createLiveCheck } from './live-check';

const PAUSE_MS = LIMITS.checkPauseMs;

const fake = vi.hoisted(() => ({
  checks: [] as { source: string; args: string[]; files: unknown; cancelled: boolean; finish: (result: unknown) => void }[],
}));

vi.mock('./compiler', () => ({
  check: (source: string, args: string[], files: unknown) => {
    let finish: (result: unknown) => void = () => {};
    const result = new Promise((resolve) => { finish = resolve; });
    const job = { source, args, files, cancelled: false, finish };
    fake.checks.push(job);
    return { result, cancel: () => { job.cancelled = true; } };
  },
}));

const log = (line: number, what: string) => `main.cpp:${line}:5: error: ${what}\n`;
const code = (source: string, std: Standard, files: Files = {}) => ({ source, std, files });
const ran = (text: string, ms = 150) => ({ ok: false, log: text, ms, reason: null });

function setup() {
  const reports: { source: string; lines: number[] }[] = [];
  const live = createLiveCheck((c) => reports.push({ source: c.source, lines: c.diagnostics.map((d) => d.line) }));
  return { live, reports };
}

const settle = async () => {
  for (let i = 0; i < 5; i++) await Promise.resolve();
};

beforeEach(() => {
  vi.useFakeTimers();
  fake.checks = [];
});

afterEach(() => vi.useRealTimers());

describe('createLiveCheck', () => {
  it('waits for a pause in typing and checks only the latest code', async () => {
    const { live, reports } = setup();
    live.edited(code('a', 'c++23'));
    vi.advanceTimersByTime(PAUSE_MS - 100);
    live.edited(code('ab', 'c++23'));
    vi.advanceTimersByTime(PAUSE_MS - 100);
    expect(fake.checks).toHaveLength(0);
    vi.advanceTimersByTime(100);
    expect(fake.checks.map((c) => c.source)).toEqual(['ab']);
    expect(fake.checks[0]!.args).toContain('-fsyntax-only');
    expect(fake.checks[0]!.args).toContain('-std=c++23');
    fake.checks[0]!.finish(ran(log(3, 'expected expression')));
    await settle();
    expect(reports).toEqual([{ source: 'ab', lines: [3] }]);
  });

  it('drops a result for code that changed while it was checked, then checks again', async () => {
    const { live, reports } = setup();
    live.edited(code('a', 'c++23'));
    vi.advanceTimersByTime(PAUSE_MS);
    live.edited(code('ab', 'c++23'));
    vi.advanceTimersByTime(PAUSE_MS * 4);
    expect(fake.checks).toHaveLength(1);
    fake.checks[0]!.finish(ran(log(1, 'old')));
    await settle();
    expect(reports).toEqual([]);
    vi.advanceTimersByTime(PAUSE_MS);
    expect(fake.checks.map((c) => c.source)).toEqual(['a', 'ab']);
    fake.checks[1]!.finish(ran(''));
    await settle();
    expect(reports).toEqual([{ source: 'ab', lines: [] }]);
  });

  it('waits as long as the last check took before starting another', async () => {
    const { live } = setup();
    live.edited(code('a', 'c++23'));
    vi.advanceTimersByTime(PAUSE_MS);
    fake.checks[0]!.finish(ran('', 3000));
    await settle();
    live.edited(code('b', 'c++23'));
    vi.advanceTimersByTime(2999);
    expect(fake.checks).toHaveLength(1);
    vi.advanceTimersByTime(1);
    expect(fake.checks).toHaveLength(2);
  });

  it('checks again when only the standard changes', () => {
    const { live } = setup();
    live.edited(code('a', 'c++23'));
    vi.advanceTimersByTime(PAUSE_MS);
    live.edited(code('a', 'c++20'));
    expect(fake.checks.map((c) => c.args.find((a) => a.startsWith('-std=')))).toEqual(['-std=c++23']);
  });

  it('stays quiet while a run is going and catches up afterwards', async () => {
    const { live } = setup();
    live.edited(code('a', 'c++23'));
    vi.advanceTimersByTime(PAUSE_MS);
    live.hold(true);
    expect(fake.checks[0]!.cancelled).toBe(true);
    live.edited(code('ab', 'c++23'));
    vi.advanceTimersByTime(PAUSE_MS * 10);
    expect(fake.checks).toHaveLength(1);
    live.hold(false);
    vi.advanceTimersByTime(PAUSE_MS);
    expect(fake.checks.map((c) => c.source)).toEqual(['a', 'ab']);
  });

  it('skips code a run has already compiled', () => {
    const { live } = setup();
    live.edited(code('a', 'c++23'));
    live.known(code('a', 'c++23'));
    vi.advanceTimersByTime(PAUSE_MS * 4);
    expect(fake.checks).toHaveLength(0);
  });

  it('does nothing when turned off, and checks the current code when turned back on', () => {
    const { live } = setup();
    live.enable(false);
    live.edited(code('a', 'c++23'));
    vi.advanceTimersByTime(PAUSE_MS * 4);
    expect(fake.checks).toHaveLength(0);
    live.enable(true);
    vi.advanceTimersByTime(PAUSE_MS);
    expect(fake.checks.map((c) => c.source)).toEqual(['a']);
  });

  it('keeps the old marks when the compiler fails or the check is skipped', async () => {
    const { live, reports } = setup();
    live.edited(code('a', 'c++23'));
    vi.advanceTimersByTime(PAUSE_MS);
    fake.checks[0]!.finish({ ok: false, log: '', ms: 10, reason: 'the compiler worker crashed' });
    await settle();
    live.edited(code('b', 'c++23'));
    vi.advanceTimersByTime(PAUSE_MS);
    fake.checks[1]!.finish(null);
    await settle();
    expect(reports).toEqual([]);
    vi.advanceTimersByTime(PAUSE_MS);
    expect(fake.checks.map((c) => c.source)).toEqual(['a', 'b', 'b']);
  });
});
