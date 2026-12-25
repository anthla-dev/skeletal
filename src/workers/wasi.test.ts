import { describe, expect, it } from 'vitest';
import { createPipe, pipeState } from '../core/pipe';
import { PipeOut } from './wasi';

describe('what a program prints to the other one', () => {
  it('is noted before the other one can read it, so that an answer never comes before its question', () => {
    const pipe = createPipe();
    const sentWhenNoted: number[] = [];
    const out = new PipeOut(pipe, () => sentWhenNoted.push(pipeState(pipe).written));
    out.fd_write(new Uint8Array([53, 10]));
    expect(sentWhenNoted).toEqual([0]);
    expect(pipeState(pipe).written).toBe(2);
  });
});
