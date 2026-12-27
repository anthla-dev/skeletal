import type { Ref } from 'react';
import type { CaseField } from '../core/case-text';
import { formatMemory, formatTime } from '../core/format';
import type { Checker, Standard, TestCase } from '../core/problem';
import type { CaseState } from '../core/run';
import { VERDICT_LABELS, verdictTone } from '../core/verdicts';
import type { GccCheck } from '../services/gcc-check';
import { CaseOutcome } from './CaseOutcome';
import { CaseText } from './CaseText';
import { GccOpinion } from './GccOpinion';

interface Props {
  ref: Ref<HTMLElement>;
  index: number;
  test: TestCase;
  state?: CaseState;
  canRemove: boolean;
  checker: Checker;
  std: Standard;
  gcc?: GccCheck;
  onChange: (patch: Partial<TestCase>) => void;
  onOpen: (field: CaseField) => void;
  onRemove: () => void;
  onRun: () => void;
  onJump: (line: number, file?: string) => void;
  onUseOutput: () => void;
  onAskGcc: () => void;
  onCancelGcc: () => void;
}

const JUDGED_BY: Partial<Record<Checker, string>> = { custom: 'checker', interactive: 'interactor' };

export function CaseCard({ ref, index, test, state, canRemove, checker, std, gcc, onChange, onOpen, onRemove, onRun, onJump, onUseOutput, onAskGcc, onCancelGcc }: Props) {
  const result = state?.status === 'done' ? state.result : null;
  const tone = result ? verdictTone(result.verdict) : state ? state.status : 'idle';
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
          <CaseOutcome result={result} onUseOutput={onUseOutput} onJump={onJump} />
          {checker !== 'interactive' && <GccOpinion std={std} check={gcc} onAsk={onAskGcc} onCancel={onCancelGcc} />}
        </div>
      )}
    </section>
  );
}
