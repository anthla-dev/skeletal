import { BRUTE } from '../core/files';
import { count } from '../core/format';
import type { Problem } from '../core/problem';
import { VERDICT_LABELS } from '../core/verdicts';
import { createStore } from './store';
import { startStress, type StressEvent, type StressHandle } from './stress';

export interface StressState {
  phase: 'idle' | 'compiling' | 'running' | 'done';
  runs: number;
  message: string | null;
  found: boolean;
}

const IDLE: StressState = { phase: 'idle', runs: 0, message: null, found: false };

export const isStressing = (s: StressState) => s.phase === 'compiling' || s.phase === 'running';

export function createStressTest(keepInput: (input: string, expected: string | null) => string) {
  const state = createStore<StressState>(IDLE);
  let current: { token: object; handle: StressHandle } | null = null;

  const end = (message: string, found = false) => state.update(({ runs }) => ({ phase: 'done', runs, message, found }));
  const stopped = () => `Stopped after ${count(state.get().runs)} matching runs`;

  const onEvent = (token: object, event: StressEvent) => {
    if (current?.token !== token) return;
    switch (event.type) {
      case 'compiling':
        return;
      case 'progress':
        state.set({ phase: 'running', runs: event.runs, message: null, found: false });
        return;
      case 'passed':
        current = null;
        end(`All ${count(event.runs)} random tests matched ${BRUTE} (${(event.ms / 1000).toFixed(1)} s)`);
        return;
      case 'failed':
        current = null;
        end(event.message === 'stopped' ? stopped() : event.message);
        return;
      case 'found': {
        current = null;
        const what = event.expected === null ? event.reason : `${VERDICT_LABELS[event.verdict]}: ${event.reason}`;
        end(`Stress run ${count(event.run)}: ${what}. ${keepInput(event.input, event.expected)}`, true);
      }
    }
  };

  const cancel = () => {
    current?.handle.cancel();
    current = null;
    if (isStressing(state.get())) end(stopped());
  };

  return {
    state,
    cancel,
    say: (message: string) => state.set({ ...IDLE, phase: 'done', message }),

    reset() {
      cancel();
      state.set(IDLE);
    },

    start(problem: Problem) {
      cancel();
      state.set({ ...IDLE, phase: 'compiling' });
      const token = {};
      current = { token, handle: { cancel: () => {} } };
      current.handle = startStress(problem, (event) => onEvent(token, event));
    },
  };
}
