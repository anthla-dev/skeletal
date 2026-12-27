import { describe } from './describe.js';
import { keep } from './life.js';

export { bookmarkAddress } from './bookmark.js';
export { end } from './life.js';
export { loadRunner, startWorker } from './workers.js';

let work = [];

export const keepWork = (texts) => { work = texts; };

export const keptWork = () => work;

export function listenToPage(name, act, isFirst) {
  addEventListener(name, act, isFirst);
  keep(act, () => removeEventListener(name, act, isFirst));
}

export const loadEditors = () => import('./editors.js').catch((error) => Promise.reject(describe(error)));

export async function openTerminal(host, font, fontSize, hear) {
  const terminal = await import('./terminal.js');
  return terminal.openTerminal(host, font, fontSize, hear);
}
