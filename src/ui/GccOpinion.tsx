import { formatTime } from '../core/format';
import type { Standard } from '../core/problem';
import { VERDICT_LABELS, verdictTone } from '../core/verdicts';
import { CODEFORCES_GCC, EXPLORER_HOST } from '../engine/contract';
import type { GccCheck } from '../services/gcc-check';
import { CaseOutcome } from './CaseOutcome';

export function GccOpinion({ std, check, onAsk, onCancel }: { std: Standard; check?: GccCheck; onAsk: () => void; onCancel: () => void }) {
  const gcc = `GCC ${CODEFORCES_GCC[std].version}`;
  const result = check?.result;
  return (
    <div className="gcc" role="group" aria-label={`${gcc} on Compiler Explorer`}>
      <div className="gcc-head">
        {check && <b>{gcc}</b>}
        {check && !result && <span className="badge pending running">Running on {EXPLORER_HOST}</span>}
        {result && <span className={`badge tone-${verdictTone(result.verdict)}`}>{VERDICT_LABELS[result.verdict]}</span>}
        {result?.timeMs !== undefined && <span className="metrics">{formatTime(result.timeMs)}</span>}
        {check && !result ? (
          <button type="button" className="ghost" onClick={onCancel}>Cancel</button>
        ) : (
          <button
            type="button"
            className="ghost"
            onClick={onAsk}
            title={`Sends main.cpp, the files it includes and this input to Compiler Explorer (${EXPLORER_HOST}), which runs them with ${gcc}, as Codeforces does`}
          >
            {check ? 'Check again' : `Check with ${gcc}`}
          </button>
        )}
      </div>
      {result && <CaseOutcome result={result} />}
    </div>
  );
}
