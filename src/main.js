import { CLANG_VERSION } from './engine/constants.js';
import { __wbg_reset_state as forgetEverything, initSync, isBroken, start, startAgain } from './engine/page.js';
import PAGE from './engine/page.wasm?url';
import { loadEditors } from './page/browser.js';
import { describe } from './page/describe.js';
import { endEverything } from './page/life.js';
import { deleteOldSaves } from './page/old-saves.js';
import { load } from './page/workers.js';

const root = document.getElementById('root');

function showFailure(error) {
  root.replaceChildren(document.getElementById('failure').content);
  root.querySelector('pre').textContent = describe(error);
}

function recover(error) {
  endEverything();
  root.replaceChildren();
  try {
    forgetEverything();
    startAgain(root, CLANG_VERSION, describe(error));
  } catch (again) {
    showFailure(again);
  }
}

const check = (error) => queueMicrotask(() => {
  if (isBroken()) recover(error);
});

const workOffline = () => import.meta.env.PROD && navigator.serviceWorker.register(`${import.meta.env.BASE_URL}sw.js`);

async function open() {
  const module = await load(PAGE);
  loadEditors().then(workOffline).catch(() => {});
  initSync({ module });
  root.replaceChildren();
  start(root, CLANG_VERSION);
  addEventListener('error', ({ error, message }) => check(error ?? message));
  addEventListener('unhandledrejection', ({ reason }) => check(reason));
}

deleteOldSaves();
open().catch(showFailure);
