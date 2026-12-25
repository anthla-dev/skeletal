import { describe, expect, it } from 'vitest';
import { decisionOf } from './decision';

describe('what a checker or interactor says with its exit code', () => {
  it('follows testlib.h: accepted, wrong, wrong format, leftover output, ended early, points, a part of them, or its own failure', () => {
    expect([0, 1, 2, 4, 8, 7, 50, 66, 250, 3, 5, 251, 255].map(decisionOf)).toEqual([
      'accepted', 'rejected', 'rejected', 'rejected', 'rejected', 'partial', 'partial', 'partial', 'partial', 'failed', 'failed', 'failed', 'failed',
    ]);
  });
});
