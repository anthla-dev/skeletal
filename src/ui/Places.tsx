import { Fragment } from 'react';
import { lineOf } from '../core/diagnostics';
import type { Place, Share } from '../engine/contract';

type Jump = (line: number, file?: string) => void;

const Line = ({ place, onJump }: { place: Place; onJump: Jump }) => (
  <>
    {!place.exact && 'the function at '}
    <button type="button" className="place" onClick={() => onJump(place.line, place.file)}>{lineOf(place)}</button>
  </>
);

const BEFORE_A_CALL = ['', ', called from ', ', from '];

export function CrashPlaces({ places, onJump }: { places: Place[]; onJump: Jump }) {
  if (!places.length) return null;
  return (
    <p className="places">
      It stopped {places[0]?.exact ? 'on ' : 'in '}
      {places.map((place, i) => (
        <Fragment key={i}>
          {BEFORE_A_CALL[Math.min(i, BEFORE_A_CALL.length - 1)]}
          <Line place={place} onJump={onJump} />
        </Fragment>
      ))}
      .
    </p>
  );
}

export function HotLines({ hot, onJump }: { hot: Share[]; onJump: Jump }) {
  if (!hot.length) return null;
  return (
    <p className="places">
      {hot.map((share, i) => (
        <Fragment key={i}>
          {i > 0 && (i === hot.length - 1 ? ' and ' : ', ')}
          {share.percent}% {i === 0 && 'of the time went '}to <Line place={share} onJump={onJump} />
        </Fragment>
      ))}
      .
    </p>
  );
}
