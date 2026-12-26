import { beforeEach, describe, expect, it, vi } from 'vitest';
import { freshProblem, withCaseChanged, type Problem } from '../core/problem';
import type { Reply } from './explorer';
import { answered as reply, type Said } from './explorer.test-support';
import { createGccChecks } from './gcc-check';
import { createStore } from './store';

interface Request {
  source: string;
  files: { filename: string; contents: string }[];
  options: { userArguments: string; executeParameters: { stdin: string } };
}

const fake = vi.hoisted(() => ({
  asked: [] as { compiler: string; body: Request; answer: (said: Reply | null) => void }[],
  cancelled: 0,
  checked: [] as string[],
}));

const empty: Partial<Said> = { ran: true, ms: 15 };

vi.mock('./explorer', () => ({
  send: (compiler: string, body: string) => {
    let answer: (said: Reply | null) => void = () => {};
    const said = new Promise<Reply | null>((resolve) => { answer = resolve; });
    fake.asked.push({ compiler, body: JSON.parse(body) as Request, answer });
    return {
      reply: said,
      cancel: () => {
        fake.cancelled++;
        answer(null);
      },
    };
  },
}));

vi.mock('./judge', () => ({
  askChecker: async (_control: unknown, _problem: Problem, _test: unknown, output: string) => {
    fake.checked.push(output);
    if (output.startsWith('broken')) throw new Error('checker.cpp did not compile');
    const right = output.startsWith('right');
    return {
      exit: right ? 0 : 1, trap: null, wallMs: 5, memoryBytes: 0, timedOut: false, stuck: false, endedAt: 0, error: null, check: null, diff: null,
      stdoutBytes: 0, stdout: new Uint8Array(0), stderr: new TextEncoder().encode(right ? 'ok' : 'no'),
    };
  },
}));

const SOURCE = '#include "lib.h"\nint main() {}\n';

function start(patch: Partial<Problem> = {}, input = '1 2\n', expected = '3') {
  const fresh = freshProblem(SOURCE);
  const id = fresh.tests[0]!.id;
  const problem = createStore<Problem>({ ...withCaseChanged(fresh, id, { input, expected }), files: { 'lib.h': '#pragma once\n', in1: 'mine' }, ...patch });
  const gcc = createGccChecks(problem);
  const edit = (change: Partial<Problem>) => problem.update((p) => ({ ...p, ...change }));
  return { problem, gcc, id, edit, check: () => gcc.checks.get()[id], said: () => gcc.checks.get()[id]?.result };
}

const settle = () => new Promise((resolve) => setTimeout(resolve));

async function answered(said: Partial<Said>, patch: Partial<Problem> = {}, expected = '3') {
  const t = start(patch, '1 2\n', expected);
  void t.gcc.ask(t.id);
  fake.asked.at(-1)!.answer(reply({ ...empty, ...said }));
  await settle();
  return t.said();
}

beforeEach(() => {
  fake.asked = [];
  fake.cancelled = 0;
  fake.checked = [];
});

describe('checking a case with the GCC of Codeforces', () => {
  it('sends the code, the files it includes and one input, to the version for the standard', () => {
    const t = start({ std: 'c++20' });
    void t.gcc.ask(t.id);
    t.edit({ std: 'c++23' });
    void t.gcc.ask(t.id);
    expect(fake.asked.map(({ compiler }) => compiler)).toEqual(['g132', 'g142']);
    expect(fake.asked[1]!.body).toMatchObject({
      source: SOURCE,
      files: [{ filename: 'lib.h', contents: '#pragma once\n' }],
      options: { userArguments: '-std=c++23 -O2 -DONLINE_JUDGE', executeParameters: { stdin: '1 2\n' } },
    });
  });

  it('judges what comes back as Run does', async () => {
    expect(await answered({ stdout: '3\n' })).toMatchObject({ verdict: 'AC', timeMs: 15, stdout: '3\n', stdoutBytes: 2 });
    expect(await answered({ stdout: '4\n' })).toMatchObject({ verdict: 'WA', checkMessage: '1st token differs: expected \'3\', found \'4\'', diff: { rows: [{ expected: '3', actual: '4' }] } });
    expect(await answered({ stdout: '4\n' }, {}, ' \n')).toMatchObject({ verdict: 'RAN' });
    expect(await answered({ code: 139, stderr: 'oh\n' })).toMatchObject({ verdict: 'RE', reason: 'Segmentation fault', stderr: 'oh\n' });
    expect(await answered({ code: 3 })).toMatchObject({ verdict: 'RE', reason: 'exit code 3' });
    expect(await answered({ code: 143, timedOut: true })).toMatchObject({ verdict: 'TLE', reason: 'godbolt.org stopped the program because it took too long' });
    expect(await answered({ stdout: '3\n', ms: null })).not.toHaveProperty('timeMs');
  });

  it('gives no verdict on output that was cut', async () => {
    expect(await answered({ stdout: '3\n', truncated: true })).toMatchObject({ verdict: 'IE', reason: expect.stringContaining('keeps only 32 KB') });
  });

  it('gives no verdict on a program that was killed, since it gets less memory there than many problems allow', async () => {
    expect(await answered({ code: 137, ms: 300 })).toMatchObject({ verdict: 'IE', reason: expect.stringContaining('only 200 MB of memory'), timeMs: 300 });
    expect(await answered({ code: 137, timedOut: true })).toMatchObject({ verdict: 'TLE' });
    expect(await answered({ code: 137, truncated: true })).toMatchObject({ verdict: 'IE', reason: expect.stringContaining('keeps only 32 KB') });
  });

  it('allows for half a processor core before it calls a program too slow', async () => {
    const second = { timeLimitMs: 1000 };
    const slow = 'took 2000 ms there, over the time limit of 1000 ms; programs get half a processor core there, so it may still be fast enough';
    expect(await answered({ stdout: '3\n', ms: 1000 }, second)).toMatchObject({ verdict: 'AC', reason: '' });
    expect(await answered({ stdout: '3\n', ms: 2000 }, second)).toMatchObject({ verdict: 'SLOW', reason: slow, timeMs: 2000 });
    expect(await answered({ stdout: '3\n', ms: 2001 }, second)).toMatchObject({ verdict: 'TLE', reason: 'took 2001 ms there, over 2 times the time limit of 1000 ms' });
    expect(await answered({ stdout: '4\n', ms: 2000 }, second)).toMatchObject({ verdict: 'WA', diff: { rows: [{ expected: '3', actual: '4' }] } });
    expect(await answered({ stdout: '3\n', ms: 2000 }, second, '')).toMatchObject({ verdict: 'RAN', reason: `no expected output to compare against; ${slow}` });
    expect(await answered({ stdout: 'right\n', ms: 2000 }, { ...second, checker: 'custom' })).toMatchObject({ verdict: 'SLOW', reason: slow });
  });

  it('shows the compiler’s messages when the code doesn’t compile', async () => {
    const build = { ...empty, ran: false, code: 1, stderr: 'main.cpp: In function\n\x1b[01m\x1b[Kmain.cpp:2:1:\x1b[m\x1b[K \x1b[01;31m\x1b[Kerror: \x1b[m\x1b[Kexpected \';\'\n' };
    expect(await answered({ code: -1, ran: false, build, stderr: 'Build failed\n' })).toMatchObject({
      verdict: 'CE', reason: 'main.cpp:2:1: error: expected \';\'', stderr: 'main.cpp: In function\nmain.cpp:2:1: error: expected \';\'\n',
    });
    expect(await answered({ code: -1, ran: false, build: { ...build, timedOut: true } })).toMatchObject({ verdict: 'IE', reason: 'godbolt.org stopped the compiler because it took too long' });
  });

  it('lets checker.cpp decide in this browser, and says when it can’t', async () => {
    const custom = { checker: 'custom' as const };
    expect(await answered({ stdout: '7\n' }, custom, '')).toMatchObject({ verdict: 'WA', checkMessage: 'no', stdout: '7\n', timeMs: 15 });
    expect(await answered({ stdout: 'broken\n' }, custom)).toMatchObject({ verdict: 'IE', reason: 'checker.cpp did not compile' });
    expect(await answered({ stdout: '7\n', code: 1 }, custom)).toMatchObject({ verdict: 'RE' });
    expect(fake.checked).toEqual(['7\n', 'broken\n']);
  });

  it('says why Compiler Explorer didn’t answer', async () => {
    const t = start();
    void t.gcc.ask(t.id);
    fake.asked.at(-1)!.answer({ status: 429, text: '7' });
    await settle();
    expect(t.said()).toMatchObject({ id: t.id, verdict: 'IE', reason: 'Compiler Explorer (godbolt.org) is busy; try again in 7 s' });
    expect(t.said()).not.toHaveProperty('stdout');
  });

  it('forgets an answer once it is about something else, and stops asking', async () => {
    const changes: ((t: ReturnType<typeof start>) => void)[] = [
      (t) => t.edit({ source: 'int main() { return 0; }\n' }),
      (t) => t.edit({ std: 'c++20' }),
      (t) => t.edit({ timeLimitMs: 500 }),
      (t) => t.edit({ files: { 'lib.h': '' } }),
      (t) => t.edit({ checker: 'lines' }),
      (t) => t.edit({ eps: 0.5 }),
      (t) => t.edit({ tests: [] }),
      (t) => t.problem.update((p) => withCaseChanged(p, t.id, { input: '5 5\n' })),
    ];
    for (const [i, change] of changes.entries()) {
      const t = start();
      void t.gcc.ask(t.id);
      change(t);
      expect(t.check()).toBeUndefined();
      expect(fake.cancelled).toBe(i + 1);
      await settle();
      expect(t.check()).toBeUndefined();
    }
    const kept = start();
    void kept.gcc.ask(kept.id);
    fake.asked.at(-1)!.answer(reply({ ...empty, stdout: '3\n' }));
    await settle();
    kept.edit({ name: 'A. Sum', memoryLimitMb: 64 });
    expect(kept.said()?.verdict).toBe('AC');
    kept.edit({ source: `${SOURCE}\n` });
    expect(kept.check()).toBeUndefined();
  });

  it('gives up on a question once it is asked again, and on Cancel', async () => {
    const t = start();
    void t.gcc.ask(t.id);
    void t.gcc.ask(t.id);
    expect(fake.cancelled).toBe(1);
    await settle();
    expect(t.check()).toMatchObject({ result: null });
    fake.asked[1]!.answer(reply({ ...empty, stdout: '3\n' }));
    await settle();
    expect(t.said()?.verdict).toBe('AC');
    void t.gcc.ask(t.id);
    expect(t.check()).toMatchObject({ result: null });
    t.gcc.cancel(t.id);
    await settle();
    expect(t.check()).toBeUndefined();
  });
});
