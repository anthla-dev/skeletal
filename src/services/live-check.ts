import { parseDiagnostics, type Diagnostic } from '../core/diagnostics';
import type { Standard } from '../core/problem';
import { checkArgs } from '../core/toolchain';
import { check } from './compiler';

interface Target {
  source: string;
  std: Standard;
}

interface Checked extends Target {
  diagnostics: Diagnostic[];
}

export const PAUSE_MS = 500;

const same = (a: Target | null, b: Target | null) => !!a && !!b && a.source === b.source && a.std === b.std;

export function createLiveCheck(report: (checked: Checked) => void) {
  let timer: ReturnType<typeof setTimeout> | undefined;
  let job: { cancel: () => void } | null = null;
  let wanted: Target | null = null;
  let done: Target | null = null;
  let held = false;
  let on = true;
  let lastMs = 0;

  const schedule = () => {
    clearTimeout(timer);
    timer = undefined;
    if (!on || held || job || !wanted || same(wanted, done)) return;
    timer = setTimeout(start, Math.max(PAUSE_MS, lastMs));
  };

  function start() {
    timer = undefined;
    const target = wanted;
    if (!on || held || job || !target || same(target, done)) return;
    const current = check(target.source, checkArgs(target.std));
    job = current;
    void current.result.catch(() => null).then((result) => {
      if (job !== current) return;
      job = null;
      if (result) {
        lastMs = result.ms;
        done = target;
        if (!result.reason && same(target, wanted)) report({ ...target, diagnostics: parseDiagnostics(result.log) });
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
    edited(source: string, std: Standard) {
      wanted = { source, std };
      schedule();
    },

    known(source: string, std: Standard) {
      done = { source, std };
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
