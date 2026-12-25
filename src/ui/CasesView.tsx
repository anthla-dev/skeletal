import { caseTab } from '../core/case-text';
import { BRUTE, GENERATOR } from '../core/files';
import { count } from '../core/format';
import { LIMITS } from '../core/limits';
import { isBusy } from '../core/run';
import { missingForStress } from '../core/templates';
import { MOD_KEY } from '../services/platform';
import { isStressing, type StressState } from '../services/stress-test';
import type { Workspace } from '../services/workspace';
import { CaseCard } from './CaseCard';
import type { CaseCards } from './hooks/useAddCase';
import { useStore } from './hooks/useStore';
import { Icon } from './Icon';
import { VerdictStrip } from './VerdictStrip';

function stressStatus(stress: StressState): string | null {
  if (stress.phase === 'compiling') return `Stress test: compiling main.cpp, ${BRUTE} and ${GENERATOR}…`;
  if (stress.phase === 'running') return `Stress test: ${count(stress.runs)} random ${stress.runs === 1 ? 'test' : 'tests'} matched ${BRUTE} so far…`;
  return stress.message;
}

export function CasesView({ workspace, cards, onAdd }: { workspace: Workspace; cards: CaseCards; onAdd: () => void }) {
  const problem = useStore(workspace.problem);
  const run = useStore(workspace.run);
  const stress = useStore(workspace.stress);
  const gcc = useStore(workspace.gcc);
  const full = problem.tests.length >= LIMITS.maxCases;
  const busy = isBusy(run) || isStressing(stress);
  const interactive = problem.checker === 'interactive';
  const missing = missingForStress(problem.files);
  const stressTitle = interactive
    ? 'Stress tests don’t work with an interactor'
    : missing.length ? `Make ${missing.join(' and ')} to find an input that breaks main.cpp`
      : `Run ${GENERATOR}, ${BRUTE} and main.cpp on up to ${count(LIMITS.stressRuns)} random inputs until they disagree`;
  const status = stressStatus(stress);
  return (
    <>
      <div className="cases-toolbar">
        {busy ? (
          <button type="button" className="run stop" onClick={workspace.stop}><Icon name="debug-stop" />Stop</button>
        ) : (
          <button type="button" className="run" onClick={() => workspace.runCases('all')} title={`${MOD_KEY}+Enter`}>
            <Icon name="play" />Run all cases
          </button>
        )}
        <span className="toolbar-hint">{MOD_KEY}+Enter</span>
        <button
          type="button"
          className="ghost stress"
          onClick={workspace.stressTest}
          disabled={busy || interactive}
          title={stressTitle}
        >
          <Icon name="beaker" />Stress test
        </button>
      </div>
      {status && <p className={`stress-status${stress.found ? ' found' : ''}`} role="status">{status}</p>}
      <VerdictStrip run={run} tests={problem.tests} std={problem.std} />
      <div className="cases">
        {problem.tests.map((t, i) => (
          <CaseCard
            key={t.id}
            ref={(el) => { cards.current[t.id] = el; }}
            index={i}
            test={t}
            state={run.cases[t.id]}
            canRemove={problem.tests.length > 1}
            checker={problem.checker}
            std={problem.std}
            gcc={gcc[t.id]}
            onChange={(patch) => workspace.updateCase(t.id, patch)}
            onOpen={(field) => workspace.openFile(caseTab(t.id, field))}
            onRemove={() => workspace.removeCase(t.id)}
            onRun={() => workspace.runCases({ caseId: t.id })}
            onUseOutput={() => workspace.copyOutputToExpected(t.id)}
            onAskGcc={() => void workspace.askGcc(t.id)}
            onCancelGcc={() => workspace.cancelGcc(t.id)}
          />
        ))}
        <div className="cases-foot">
          <button
            type="button"
            className="ghost"
            onClick={onAdd}
            disabled={full}
            title={full ? `A problem can have at most ${LIMITS.maxCases} cases` : undefined}
          >
            Add case
          </button>
        </div>
      </div>
    </>
  );
}
