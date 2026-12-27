import init, { CodeHelp, startRun } from '../src/engine/probe.js';
import PROBE from '../src/engine/probe.wasm?url';

await init({ module_or_path: PROBE });

export const problem = (source, patch = {}) => ({
  std: 'c++23', source, files: {}, tests: [], timeLimitMs: 2000, memoryLimitMb: 256, checker: 'tokens', eps: 1e-6, ...patch,
});

const saved = (asked) => JSON.stringify({ kind: 'skeletal-problem', version: 1, name: '', ...asked });

const hears = (listener) => (event) => listener(JSON.parse(event));

export const cases = (...texts) => texts.map(([input, expected]) => ({ input, expected }));

export const start = (asked, listener) => startRun(saved(asked), hears(listener));

export function judge(asked, onEvent = () => {}) {
  return new Promise((resolve) => {
    const events = [];
    const run = start(asked, (event) => {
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

export function openHelp(asked, listener) {
  const help = new CodeHelp(saved(asked), hears(listener));
  return {
    follow: (clangd, squiggles) => help.follow(clangd, squiggles),
    edited: (changed) => help.edited(saved(changed)),
    ask: async (about, line, column, trigger) => JSON.parse(await help.ask(about, trigger, line, column)),
    close: () => help.free(),
  };
}

export function check(source, patch) {
  return new Promise((resolve) => {
    const help = openHelp(problem(''), ({ diagnostics }) => {
      if (!diagnostics) return;
      help.close();
      resolve(diagnostics);
    });
    help.follow(false, true);
    help.edited(problem(source, patch));
  });
}
