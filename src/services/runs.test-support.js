import { CodeHelp, startRun } from '../engine/page.js';

export const problem = (source, patch = {}) => ({
  std: 'c++23', source, files: {}, tests: [], timeLimitMs: 2000, memoryLimitMb: 256, checker: 'tokens', eps: 1e-6, ...patch,
});

export const cases = (...texts) => texts.map(([input, expected], i) => ({ id: `c${i}`, input, expected }));

export function judge(asked, onEvent = () => {}) {
  return new Promise((resolve) => {
    const events = [];
    const run = startRun(asked, (event) => {
      events.push(event);
      onEvent(event, () => run.cancel());
      if (event.type === 'finished' || event.type === 'failed') resolve(events);
    });
  });
}

export const results = (events) => events.flatMap((event) => (event.type === 'caseFinished' ? [event.result] : []));

export async function build(source, patch) {
  const events = await judge(problem(source, { tests: cases(['', null]), ...patch }), ({ type }, stop) => type === 'compiled' && stop());
  return events.find(({ type }) => type === 'compiled').result;
}

export function check(source, patch) {
  return new Promise((resolve) => {
    const help = new CodeHelp(problem(''), (event) => {
      if (!event.diagnostics) return;
      help.free();
      resolve(event.diagnostics);
    });
    help.follow(false, true);
    help.edited(problem(source, patch));
  });
}
