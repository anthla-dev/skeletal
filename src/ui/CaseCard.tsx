import type { Ref } from 'react';
import type { CaseField } from '../core/case-text';
import { formatBytes, formatMemory, formatTime } from '../core/format';
import { LIMITS } from '../core/limits';
import type { Checker, TestCase } from '../core/problem';
import type { CaseState } from '../core/run';
import { VERDICT_LABELS, isFailure, verdictTone } from '../core/verdicts';
import { CaseText } from './CaseText';
import { DiffView } from './DiffView';
import { TranscriptView } from './TranscriptView';

interface Props {
  ref: Ref<HTMLElement>;
  index: number;
  test: TestCase;
  state?: CaseState;
  canRemove: boolean;
  checker: Checker;
  onChange: (patch: Partial<TestCase>) => void;
  onOpen: (field: CaseField) => void;
  onRemove: () => void;
  onRun: () => void;
  onUseOutput: () => void;
}

const JUDGED_BY: Partial<Record<Checker, string>> = { custom: 'checker', interactive: 'interactor' };

export function CaseCard({ ref, index, test, state, canRemove, checker, onChange, onOpen, onRemove, onRun, onUseOutput }: Props) {
  const result = state?.status === 'done' ? state.result : null;
  const tone = result ? verdictTone(result.verdict) : state ? state.status : 'idle';
  const failed = result && isFailure(result.verdict);
  const judge = JUDGED_BY[checker];

  return (
    <section ref={ref} className={`case tone-${tone}`} aria-label={`Case ${index + 1}`}>
      <header className="case-head">
        <h3>Case {index + 1}</h3>
        {state?.status === 'queued' && <span className="badge pending">Queued</span>}
        {state?.status === 'running' && <span className="badge pending running">Running</span>}
        {result && (
          <span className={`badge tone-${verdictTone(result.verdict)}`}>{VERDICT_LABELS[result.verdict]}</span>
        )}
        {result?.timeMs !== undefined && (
          <span className="metrics">
            <span title="Wall-clock run time in your browser">{formatTime(result.timeMs)}</span>
            <span title="Peak program memory, not counting the reserved stack">{formatMemory(result.memoryKb)}</span>
          </span>
        )}
        <span className="case-actions">
          <button type="button" className="ghost" onClick={onRun} title="Run only this case">
            Run
          </button>
          {canRemove && (
            <button type="button" className="ghost" onClick={onRemove} title="Remove this case">
              Remove
            </button>
          )}
        </span>
      </header>

      <div className="io">
        <CaseText
          label={checker === 'interactive' ? 'Input, for the interactor as input.txt' : 'Input'}
          text={test.input}
          onChange={(input) => onChange({ input })}
          onOpen={() => onOpen('input')}
        />
        <CaseText
          label={judge ? `Answer, for the ${judge} as answer.txt` : 'Expected output'}
          text={test.expected ?? ''}
          placeholder={judge ? 'Optional' : 'Leave empty to run without checking'}
          onChange={(expected) => onChange({ expected })}
          onOpen={() => onOpen('expected')}
        />
      </div>

      {result && (
        <div className="result">
          {result.reason && result.verdict !== 'AC' && <p className="reason">{result.reason}</p>}
          {result.checkMessage && failed && <p className="reason">{result.checkMessage}</p>}
          {result.diff && <DiffView diff={result.diff} />}
          {result.transcript && <TranscriptView transcript={result.transcript} open={!!failed} />}
          {result.stdout !== undefined && !result.transcript && (
            <details open={result.verdict === 'RAN' || (!!failed && !result.diff)}>
              <summary>
                Your output
                <span className="muted">
                  {' '}
                  {result.stdoutBytes} bytes{result.stdoutTruncated ? `, first ${formatBytes(LIMITS.shownStdoutChars)} shown` : ''}
                </span>
              </summary>
              <pre className="output" tabIndex={0}>{result.stdout || <em className="none">nothing printed</em>}</pre>
              {result.verdict === 'RAN' && (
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
            <details open={result.verdict === 'RE'}>
              <summary>
                Standard error
                {result.stderrTruncated && <span className="muted"> last {formatBytes(LIMITS.shownStderrChars)}</span>}
              </summary>
              <pre className="output stderr" tabIndex={0}>{result.stderr}</pre>
            </details>
          )}
        </div>
      )}
    </section>
  );
}
