import { describe, expect, it } from 'vitest';
import { judgeVerdict } from './judge';

type Judge = Parameters<typeof judgeVerdict>[1];

const text = (s: string) => new TextEncoder().encode(s);
const ran = (patch: Partial<Judge>): Judge => ({
  exit: 0, trap: null, wallMs: 5, memoryBytes: 0, timedOut: false, error: null, stdout: text(''), stderr: text(''),
  stdoutBytes: 0, check: null, diff: null, stuck: false, endedAt: 0, ...patch,
});

describe('judgeVerdict', () => {
  it('blames the checker, not the program, when it hangs, crashes or can’t run', () => {
    expect(judgeVerdict('checker', ran({ timedOut: true }), null)).toMatchObject({ verdict: 'IE', reason: 'the checker ran past the time limit' });
    expect(judgeVerdict('checker', ran({ trap: { kind: 'SIGABRT', message: 'unreachable' } }), null)).toMatchObject({ verdict: 'IE', reason: 'the checker crashed: unreachable' });
    expect(judgeVerdict('interactor', ran({ error: 'the runner worker crashed' }), null)).toMatchObject({ verdict: 'IE', reason: 'the interactor failed: the runner worker crashed' });
    expect(judgeVerdict('checker', ran({ error: 'cancelled' }), null)).toMatchObject({ verdict: 'SKIP' });
  });

  it('keeps an accepted answer slow if it was', () => {
    expect(judgeVerdict('checker', ran({}), 'took 3 s')).toMatchObject({ verdict: 'SLOW', reason: 'took 3 s' });
    expect(judgeVerdict('checker', ran({ exit: 1 }), 'took 3 s')).toMatchObject({ verdict: 'WA' });
  });

  it('shows what was said without colors, from standard output only if a checker used nothing else, and not all of a flood', () => {
    expect(judgeVerdict('checker', ran({ stderr: text('\x1b[1;32mok \x1b[0m\x1b[0m3 numbers\x1b[0m\n'), stdout: text('debug') }), null).checkMessage).toBe('ok 3 numbers');
    expect(judgeVerdict('checker', ran({ stdout: text('fine') }), null).checkMessage).toBe('fine');
    expect(judgeVerdict('interactor', ran({ stdout: text('? 5') }), null).checkMessage).toBeNull();
    expect(judgeVerdict('checker', ran({ stderr: text('x'.repeat(5000)) }), null).checkMessage).toHaveLength(2000);
  });
});
