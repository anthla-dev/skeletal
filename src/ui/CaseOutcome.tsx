import { formatBytes } from '../core/format';
import { LIMITS } from '../core/limits';
import type { CaseResult } from '../core/run';
import { isFailure } from '../core/verdicts';
import { DiffView } from './DiffView';
import { TranscriptView } from './TranscriptView';

export function CaseOutcome({ result, onUseOutput }: { result: CaseResult; onUseOutput?: () => void }) {
  const failed = isFailure(result.verdict);
  return (
    <>
      {result.reason && result.verdict !== 'AC' && <p className="reason">{result.reason}</p>}
      {result.checkMessage && failed && <p className="reason">{result.checkMessage}</p>}
      {result.diff && <DiffView diff={result.diff} />}
      {result.transcript && <TranscriptView transcript={result.transcript} open={failed} />}
      {result.stdout !== undefined && !result.transcript && (
        <details open={result.verdict === 'RAN' || (failed && !result.diff)}>
          <summary>
            Your output
            <span className="muted">
              {' '}
              {result.stdoutBytes} bytes{result.stdoutTruncated ? `, first ${formatBytes(LIMITS.shownStdoutChars)} shown` : ''}
            </span>
          </summary>
          <pre className="output" tabIndex={0}>{result.stdout || <em className="none">nothing printed</em>}</pre>
          {result.verdict === 'RAN' && onUseOutput && (
            <button
              type="button"
              className="ghost"
              onClick={onUseOutput}
              disabled={result.stdoutTruncated}
              title={result.stdoutTruncated ? `Only the first ${formatBytes(LIMITS.shownStdoutChars)} of this output was kept, so it can’t be copied whole` : undefined}
            >
              Use as expected output
            </button>
          )}
        </details>
      )}
      {result.stderr && (
        <details open={result.verdict === 'RE' || result.verdict === 'CE'}>
          <summary>
            {result.verdict === 'CE' ? 'Compiler output' : 'Standard error'}
            {result.stderrTruncated && <span className="muted"> last {formatBytes(LIMITS.shownStderrChars)}</span>}
          </summary>
          <pre className="output stderr" tabIndex={0}>{result.stderr}</pre>
        </details>
      )}
    </>
  );
}
