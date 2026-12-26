import { count, formatBytes, plural } from '../core/format';
import { exchangesOf } from '../core/transcript';
import { TURN_BYTES, type Transcript, type Turn } from '../engine/contract';

function Said({ text, bytes }: Turn) {
  if (bytes > TURN_BYTES) return <>{text}… <span className="muted">first {formatBytes(TURN_BYTES)} of {formatBytes(bytes)}</span></>;
  if (!text.endsWith('\n')) return <>{text} <span className="muted">no newline</span></>;
  return text === '\n' ? <span className="muted">empty line</span> : text.slice(0, -1);
}

export function TranscriptView({ transcript: { turns, earlier }, open }: { transcript: Transcript; open: boolean }) {
  return (
    <details open={open}>
      <summary>
        Transcript
        <span className="muted"> {earlier ? `last ${count(turns.length)} of ${count(earlier + turns.length)} messages` : plural(turns.length, 'message')}</span>
      </summary>
      {turns.length > 0 && (
        <div className="transcript" role="group" aria-label="Transcript" tabIndex={0}>
          <table>
            <thead>
              <tr>
                <th scope="col">Your program</th>
                <th scope="col">Interactor</th>
              </tr>
            </thead>
            <tbody>
              {exchangesOf(turns).map(({ program, interactor }, i) => (
                <tr key={i}>
                  <td>{program && <Said {...program} />}</td>
                  <td>{interactor && <Said {...interactor} />}</td>
                </tr>
              ))}
            </tbody>
          </table>
        </div>
      )}
    </details>
  );
}
