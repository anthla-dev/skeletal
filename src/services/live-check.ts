import type { Diagnostic } from '../core/diagnostics';
import { sameCode, type Code } from '../core/includes';
import { LIMITS } from '../core/limits';
import { checkArgs } from '../core/toolchain';
import { readLog } from '../engine/code';
import { check } from './compiler';

interface Checked extends Code {
  diagnostics: Diagnostic[];
}

export function createLiveCheck(report: (checked: Checked) => void) {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let job: { cancel: () => void } | null = null;
  let wanted: Code | null = null;
  let done: Code | null = null;
  let held = false;
  let on = true;
  let lastMs = 0;

  const schedule = () => {
    clearTimeout(timer);
    timer = undefined;
    if (!on || held || job || !wanted || sameCode(wanted, done)) return;
    timer = setTimeout(start, Math.max(LIMITS.checkPauseMs, lastMs));
  };

  function start() {
    timer = undefined;
    const target = wanted;
    if (!on || held || job || !target || sameCode(target, done)) return;
    const current = check(target.source, checkArgs(target.std), target.files);
    job = current;
    void current.result.catch(() => null).then((result) => {
      if (job !== current) return;
      job = null;
      if (result) {
        lastMs = result.ms;
        done = target;
        if (!result.reason && sameCode(target, wanted)) report({ ...target, diagnostics: readLog(result.log, Object.keys(target.files)).messages });
      }
      schedule();
    });
  }

  const drop = () => {
    clearTimeout(timer);
    timer = undefined;
    job?.cancel();
    job = null;
  };

  return {
    edited(code: Code) {
      wanted = code;
      schedule();
    },

    known(code: Code) {
      done = code;
      schedule();
    },

    hold(busy: boolean) {
      held = busy;
      if (busy) drop();
      else schedule();
    },

    enable(enabled: boolean) {
      on = enabled;
      if (enabled) schedule();
      else drop();
    },
  };
}
