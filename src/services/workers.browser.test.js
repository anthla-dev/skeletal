import { afterEach, beforeAll, beforeEach, describe, expect, it, vi } from 'vitest';
import { build, cases, judge, problem, results } from './runs.test-support.js';

const REST_MS = 1000;
const RealWorker = Worker;

const SOURCE = `#include <chrono>
#include <cstdlib>
#include <iostream>
using namespace std::chrono;
int main() {
  int ms = 0;
  std::cin >> ms;
  if (ms < 0) std::abort();
  for (auto end = steady_clock::now() + milliseconds(ms); steady_clock::now() < end;) {}
  std::cout << ms;
}`;

const wait = (ms) => new Promise((resolve) => setTimeout(resolve, ms));

describe('the worker of a program', () => {
  let started;

  beforeAll(() => build(SOURCE));

  beforeEach(() => {
    started = vi.spyOn(globalThis, 'Worker');
  });

  afterEach(() => {
    started.mockRestore();
  });

  const startsFor = async (...times) => {
    started.mockClear();
    const ended = results(await judge(problem(SOURCE, { tests: cases(...times.map((ms) => [`${ms}`, null])) })));
    expect(ended.map(({ verdict, stdout }) => (verdict === 'RAN' ? Number(stdout) : verdict))).toEqual(times.map((ms) => (ms < 0 ? 'RE' : ms)));
    await wait(0);
    return started.mock.calls.length;
  };

  it('takes the next program too, as long as they are short, and is replaced after a crash', async () => {
    expect(await startsFor(0, 0, 0, 0, 0, 0, 0, 0)).toBe(0);
    expect(await startsFor(0, -1, 0, -1)).toBe(2);
  });

  it('gives back the memory of its programs when no other follows', async () => {
    expect(await startsFor(0)).toBe(0);
    const stopped = vi.spyOn(RealWorker.prototype, 'terminate');
    for (let rest = 0; rest < 2; rest++) {
      await wait(REST_MS + 200);
      expect([stopped.mock.calls.length, started.mock.calls.length]).toEqual([1, 1]);
    }
    stopped.mockRestore();
    expect(await startsFor(0)).toBe(0);
  });

  it('is started again while its script is missing, as it can be right after a deploy', async () => {
    let missing = 2;
    started.mockImplementation(function start(script, options) {
      return new RealWorker(missing-- > 0 ? '/no-such-script.js' : script, options);
    });
    expect(await startsFor(-1, 0)).toBe(3);
  });
});
