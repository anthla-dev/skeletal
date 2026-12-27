export class Stopped extends Error {}

export interface Control {
  cancelled: boolean;
  abort: (() => void) | null;
}

export const newControl = (): Control => ({ cancelled: false, abort: null });

export const pause = (ms: number, control?: Control) => new Promise<void>((resolve) => {
  setTimeout(resolve, ms);
  if (control) control.abort = resolve;
});

export function cancel(control: Control) {
  control.cancelled = true;
  control.abort?.();
}
