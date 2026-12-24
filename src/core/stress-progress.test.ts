import { describe, expect, it } from 'vitest';
import { LIMITS } from './limits';
import { createProgress, keptInput, progressWriter, readProgress } from './stress-progress';

const bytes = (text: string) => new TextEncoder().encode(text);

describe('the notes a stress test leaves in shared memory', () => {
  it('say what is running and what matched, and keep the last input', () => {
    const progress = createProgress();
    expect(readProgress(progress)).toEqual({ matched: 0, step: 0, stage: 'gen' });
    const note = progressWriter(progress);
    note.begin('gen');
    note.keepInput(bytes('5 1 2 3 4 5'));
    note.begin('main');
    note.matched(41);
    expect(readProgress(progress)).toEqual({ matched: 41, step: 2, stage: 'main' });
    note.keepInput(bytes('1 9'));
    expect(new TextDecoder().decode(keptInput(progress))).toBe('1 9');
  });

  it('hold the largest input a generator may print', () => {
    const progress = createProgress();
    progressWriter(progress).keepInput(new Uint8Array(LIMITS.stressInputBytes).fill(65));
    expect(keptInput(progress)).toHaveLength(LIMITS.stressInputBytes);
  });
});
