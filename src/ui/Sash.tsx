import type { KeyboardEvent, PointerEvent } from 'react';
import { AREA_TITLES, type AreaId } from '../core/layout';
import { clamp } from '../core/limits';

export interface Range {
  size: number;
  min: number;
  max: number;
}

interface Props {
  id: AreaId;
  range: Range;
  onSize: (size: number) => void;
  onPointerDown: (e: PointerEvent) => void;
}

const STEP = 20;

const KEYS: Record<AreaId, { grow: string; shrink: string }> = {
  left: { grow: 'ArrowRight', shrink: 'ArrowLeft' },
  right: { grow: 'ArrowLeft', shrink: 'ArrowRight' },
  bottom: { grow: 'ArrowUp', shrink: 'ArrowDown' },
};

export function Sash({ id, range: { size, min, max }, onSize, onPointerDown }: Props) {
  const resize = (e: KeyboardEvent) => {
    const { grow, shrink } = KEYS[id];
    const to = { [grow]: size + STEP, [shrink]: size - STEP, Home: min, End: max }[e.key];
    if (to === undefined || e.ctrlKey || e.metaKey || e.altKey) return;
    e.preventDefault();
    onSize(clamp(to, min, max));
  };
  return (
    <div
      className={`sash sash-${id}`}
      role="separator"
      tabIndex={0}
      aria-orientation={id === 'bottom' ? 'horizontal' : 'vertical'}
      aria-label={`Resize the ${AREA_TITLES[id]}`}
      aria-valuenow={size}
      aria-valuemin={min}
      aria-valuemax={max}
      aria-valuetext={`${size} pixels`}
      onKeyDown={resize}
      onPointerDown={onPointerDown}
    />
  );
}
