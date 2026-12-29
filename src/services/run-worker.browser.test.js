import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { clangArgs } from '../core/toolchain';
import { compile } from './compiler';
import { newControl } from './control';
import { run } from './runner';

const REST_MS = 1000;
const { prototype: anyWorker } = Worker;

const SOURCE = `#include <chrono>
#include <cstdlib>
#include <iostream>
using namespace std::chrono;
int main() {
  int ms;
  std::cin >> ms;
  if (ms < 0) std::abort();
  for (auto end = steady_clock::now() + milliseconds(ms); steady_clock::now() < end;) {}
  std::cout << ms;
}`;

const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

describe('the worker of a program', () => {
  let program;
  let started;

  beforeAll(async () => {
    ({ program } = await compile(SOURCE, clangArgs(256, 'c++23')).result);
    await runFor(0);
  });

  beforeEach(() => {
    started = vi.spyOn(globalThis, 'Worker');
  });

  afterEach(() => {
    started.mockRestore();
  });

  const runFor = async (ms) => {
    const job = { input: new TextEncoder().encode(`${ms}\n`), expected: null, outputLimit: 1024, keepStdout: 1024, checker: 'tokens', eps: 0, sources: [] };
    const { stdout, trap } = await run(newControl(), program, job, { killAfterMs: 5000, isMeasured: false });
    return trap?.kind ?? Number(new TextDecoder().decode(stdout));
  };

  const startsFor = async (times) => {
    const starts = [];
    for (const ms of times) {
      started.mockClear();
      expect(await runFor(ms)).toBe(ms < 0 ? 'SIGABRT' : ms);
      await wait(0);
      starts.push(started.mock.calls.length);
    }
    return starts;
  };

  it('takes the next program too, as long as they are short', async () => {
    expect(await startsFor([0, 0, 0, 0, 0, 0, 0, 0])).toEqual([0, 0, 0, 0, 0, 0, 0, 0]);
  });

  it('is replaced after a crash, and once its programs have run for long enough to have used much memory', async () => {
    expect(await startsFor([-1, -1, 0, 30, 12, 12, 12, 12, 0])).toEqual([1, 1, 0, 1, 0, 1, 0, 1, 0]);
  });

  it('is never started beside a program, which would slow it down', async () => {
    const running = runFor(300);
    await wait(200);
    expect(started).not.toHaveBeenCalled();
    expect(await running).toBe(300);
    await wait(0);
    expect(started).toHaveBeenCalledOnce();
  });

  it('gives back the memory of its programs when no other follows', async () => {
    const stopped = vi.spyOn(anyWorker, 'terminate');
    expect(await startsFor([0])).toEqual([0]);
    await wait(REST_MS + 200);
    expect([stopped.mock.calls.length, started.mock.calls.length]).toEqual([1, 1]);
    await wait(REST_MS + 200);
    expect([stopped.mock.calls.length, started.mock.calls.length]).toEqual([1, 1]);
    stopped.mockRestore();
    expect(await runFor(0)).toBe(0);
  });
});
