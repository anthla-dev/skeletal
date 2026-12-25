import { LIMITS } from '../../core/limits';
import { TIMINGS, ratio, times } from './timings';
import { Table } from './parts';

const SCALE = LIMITS.timeAllowance * 1.12;
const at = (value: number) => `${(value / SCALE) * 100}%`;
const TICKS = Array.from({ length: LIMITS.timeAllowance + 1 }, (_, i) => i);

const slowest = TIMINGS.reduce((a, b) => (ratio(b) > ratio(a) ? b : a));
const fastest = TIMINGS.reduce((a, b) => (ratio(b) < ratio(a) ? b : a));

export function SpeedChart() {
  return (
    <figure className="docs-chart">
      <figcaption>
        <b>Time in Skeletal, compared with g++ -O2 on the same computer</b>
        <span>{TIMINGS.length} typical contest programs. Shorter is faster.</span>
      </figcaption>
      <div
        role="img"
        aria-label={`Bar chart of ${TIMINGS.length} programs, from ${times(ratio(fastest))} (${fastest.label}) to ${times(ratio(slowest))} (${slowest.label}). Show the times, below, has every value.`}
      >
        <div className="speed-plot">
          <div className="speed-grid">
            {TICKS.map((tick) => <span key={tick} style={{ left: at(tick) }}>{tick === 0 ? '0' : `${tick}×`}</span>)}
            <span className="speed-line" style={{ left: at(1) }}><i>as fast as g++</i></span>
            <span className="speed-line" style={{ left: at(LIMITS.timeAllowance) }}><i>allowance</i></span>
          </div>
          {TIMINGS.map((timing) => (
            <div key={timing.program} className="speed-row">
              <span className="speed-label">{timing.label}</span>
              <span className="speed-track">
                <span className="speed-bar" style={{ width: at(ratio(timing)) }} />
                <span className="speed-value" style={{ left: at(ratio(timing)) }}>{times(ratio(timing))}</span>
                <span className="speed-detail"><b>{timing.browserMs} ms</b> in Skeletal, <b>{timing.nativeMs} ms</b> with g++</span>
              </span>
            </div>
          ))}
        </div>
      </div>
      <details>
        <summary>Show the times</summary>
        <Table head={['Program', 'g++ -O2', 'Skeletal', 'Compared']}>
          {TIMINGS.map((timing) => (
            <tr key={timing.program}>
              <th scope="row">{timing.label}</th>
              <td>{timing.nativeMs} ms</td>
              <td>{timing.browserMs} ms</td>
              <td>{times(ratio(timing))}</td>
            </tr>
          ))}
        </Table>
      </details>
    </figure>
  );
}
