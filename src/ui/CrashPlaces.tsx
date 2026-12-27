import { Fragment } from 'react';
import { lineOf } from '../core/diagnostics';
import type { Place } from '../engine/contract';

const BEFORE = ['It stopped ', ', called from ', ', from '];

export function CrashPlaces({ places, onJump }: { places: Place[]; onJump: (line: number, file?: string) => void }) {
  if (!places.length) return null;
  return (
    <p className="crash">
      {places.map((place, i) => (
        <Fragment key={i}>
          {BEFORE[Math.min(i, BEFORE.length - 1)]}
          {!place.exact ? `${i === 0 ? 'in ' : ''}the function at ` : i === 0 && 'on '}
          <button type="button" className="place" onClick={() => onJump(place.line, place.file)}>{lineOf(place)}</button>
        </Fragment>
      ))}
      .
    </p>
  );
}
