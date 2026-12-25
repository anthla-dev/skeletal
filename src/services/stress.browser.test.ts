import { describe, expect, it } from 'vitest';
import { startStress, type StressEvent } from './stress';

type Request = Parameters<typeof startStress>[0];

const GEN = `#include <bits/stdc++.h>
int main(int argc, char** argv) {
    std::mt19937 rng(atoi(argv[1]));
    int n = rng() % 5 + 1;
    std::cout << n << '\\n';
    for (int i = 0; i < n; i++) std::cout << (int)(rng() % 2000000000) << ' ';
    std::cout << '\\n';
}`;

const BRUTE = `#include <bits/stdc++.h>
int main() { int n; std::cin >> n; long long s = 0; for (int i = 0; i < n; i++) { long long x; std::cin >> x; s += x; } std::cout << s << '\\n'; }`;

const OVERFLOWS = `#include <bits/stdc++.h>
int main() { int n; std::cin >> n; int s = 0; for (int i = 0; i < n; i++) { int x; std::cin >> x; s += x; } std::cout << s << '\\n'; }`;

const request = (source: string, files: Record<string, string>, runs = 20): Request => ({
  std: 'c++23', source, files, timeLimitMs: 2000, memoryLimitMb: 256, checker: 'tokens', eps: 1e-6, runs,
});

function stress(r: Request, onEvent: (event: StressEvent, cancel: () => void) => void = () => {}): Promise<StressEvent[]> {
  return new Promise((resolve) => {
    const events: StressEvent[] = [];
    const handle = startStress(r, (event) => {
      events.push(event);
      onEvent(event, () => handle.cancel());
      if (event.type === 'found' || event.type === 'passed' || event.type === 'failed') resolve(events);
    });
  });
}

describe('stress testing with the real compiler in this browser', () => {
  it('finds an input where main.cpp and brute.cpp disagree, with brute.cpp’s answer', async () => {
    const events = await stress(request(OVERFLOWS, { 'gen.cpp': GEN, 'brute.cpp': BRUTE }, 200));
    const found = events.at(-1);
    expect(found?.type).toBe('found');
    if (found?.type !== 'found') return;
    expect(found.verdict).toBe('WA');
    const [n, ...xs] = found.input.trim().split(/\s+/).map(Number);
    expect(xs).toHaveLength(n!);
    expect(found.expected?.trim()).toBe(String(xs.reduce((a, b) => a + b, 0)));
  });

  it('passes when they always agree', async () => {
    const events = await stress(request(BRUTE, { 'gen.cpp': GEN, 'brute.cpp': BRUTE }, 25));
    expect(events.at(-1)).toMatchObject({ type: 'passed', runs: 25 });
    expect(events.filter((e) => e.type === 'progress')).toHaveLength(25);
  });

  it('lets the three programs share a file, and brute.cpp include main.cpp', async () => {
    const shared = '#pragma once\n#include <cstdio>\ninline int read() { int x = 0; return std::scanf("%d", &x) == 1 ? x : 0; }\n';
    const files = {
      'read.h': shared,
      'gen.cpp': '#include "read.h"\n#include <cstdlib>\nint main(int, char** argv) { std::printf("%d\\n", std::atoi(argv[1]) + read()); }',
      'brute.cpp': '#define main solve\n#include "main.cpp"\n#undef main\nint main() { return solve(); }',
    };
    const events = await stress(request('#include "read.h"\nint main() { std::printf("%d", read() * 2); return 0; }', files, 5));
    expect(events.at(-1)).toMatchObject({ type: 'passed', runs: 5 });
  });

  it('gives gen.cpp the run number as its seed', async () => {
    const files = {
      'gen.cpp': '#include <cstdio>\nint main(int argc, char** argv) { std::puts(argv[1]); }',
      'brute.cpp': '#include <cstdio>\nint main() { int c; while ((c = std::getchar()) != EOF) std::putchar(c); }',
    };
    const events = await stress(request('#include <cstdio>\nint main() { std::puts("1"); }', files));
    expect(events.at(-1)).toMatchObject({ type: 'found', run: 2, input: '2\n', expected: '2\n', verdict: 'WA' });
  });

  it('keeps the input when brute.cpp itself fails', async () => {
    const events = await stress(request(BRUTE, { 'gen.cpp': GEN, 'brute.cpp': '#include <cstdlib>\nint main() { std::abort(); }' }));
    expect(events.at(-1)).toMatchObject({ type: 'found', run: 1, expected: null, reason: expect.stringContaining('brute.cpp') });
  });

  it('says which file is missing or does not compile', async () => {
    expect((await stress(request(BRUTE, { 'brute.cpp': BRUTE }))).at(-1)).toMatchObject({ type: 'failed', message: expect.stringContaining('gen.cpp is missing') });
    expect((await stress(request(BRUTE, { 'gen.cpp': 'int main( {', 'brute.cpp': BRUTE }))).at(-1)).toMatchObject({ type: 'failed', message: expect.stringMatching(/^gen\.cpp did not compile: .*error/) });
  });

  it('stops when asked', async () => {
    const events = await stress(request(BRUTE, { 'gen.cpp': GEN, 'brute.cpp': BRUTE }, 1000), (event, cancel) => {
      if (event.type === 'progress' && event.runs === 3) cancel();
    });
    expect(events.at(-1)).toEqual({ type: 'failed', message: 'stopped' });
  });
});
