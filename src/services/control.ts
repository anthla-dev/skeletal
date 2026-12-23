export class Stopped extends Error {}

export interface Control {
  cancelled: boolean;
  abort: (() => void) | null;
}

export const newControl = (): Control => ({ cancelled: false, abort: null });

export function cancel(control: Control) {
  control.cancelled = true;
  control.abort?.();
}
