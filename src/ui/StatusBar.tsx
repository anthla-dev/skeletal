import { countDiagnostics } from '../core/diagnostics';
import { runningCase, type RunState } from '../core/run';
import { VERDICT_LABELS } from '../core/verdicts';
import type { Workspace } from '../services/workspace';
import { useStore } from './hooks/useStore';
import { Icon, type IconName } from './Icon';

interface Props {
  workspace: Workspace;
  language: string;
}

function testStatus(run: RunState, caseNumber: (id: string | null) => number): { icon: IconName; text: string; tone?: string } {
  const { phase, summary, error } = run;
  if (error) return { icon: 'error', text: 'Run failed', tone: 'error' };
  if (phase === 'compiling') return { icon: 'loading', text: 'Compiling' };
  if (phase === 'running') {
    const { number, total } = runningCase(run);
    return { icon: 'loading', text: `Running case ${number} of ${total}` };
  }
  if (!summary) return { icon: 'beaker', text: 'Not run yet' };
  const counts = `${summary.passed}/${summary.total}`;
  switch (summary.verdict) {
    case 'AC': return { icon: 'pass', text: `${counts} accepted`, tone: 'ok' };
    case 'SLOW': return { icon: 'pass', text: `${counts} accepted, but slow`, tone: 'slow' };
    case 'RAN': return { icon: 'check', text: `Finished, ${counts} accepted` };
    case 'SKIP': return { icon: 'circle-slash', text: `Stopped, ${counts} accepted` };
    case 'CE': return { icon: 'error', text: 'Compilation error', tone: 'error' };
    default: return { icon: 'error', text: `${VERDICT_LABELS[summary.verdict]} on case ${caseNumber(summary.firstFailed)}`, tone: 'error' };
  }
}

function Clangd({ workspace }: { workspace: Workspace }) {
  const { state, message } = useStore(workspace.intelligence);
  if (state === 'off') return null;
  if (state === 'loading') return <span className="status-item" title="clangd is reading the standard headers; it takes about 20 s"><Icon name="loading" className="spin" /> clangd</span>;
  if (state === 'failed') return <span className="status-item" title={`clangd stopped: ${message ?? 'unknown error'}`}><Icon name="warning" /> clangd</span>;
  return <span className="status-item" title="clangd is ready"><Icon name="check" /> clangd</span>;
}

function Position({ workspace, language }: Props) {
  const { line, column, selected } = useStore(workspace.cursor);
  const tabSize = useStore(workspace.prefs, (p) => p.tabSize);
  return (
    <>
      <span className="status-item">Ln {line}, Col {column}{selected > 0 && ` (${selected} selected)`}</span>
      <span className="status-item">Spaces: {tabSize}</span>
      <span className="status-item">UTF-8</span>
      <span className="status-item">LF</span>
      <span className="status-item">{language}</span>
    </>
  );
}

export function StatusBar({ workspace, language }: Props) {
  const views = useStore(workspace.views);
  const run = useStore(workspace.run);
  const tests = useStore(workspace.problem, (p) => p.tests);
  const diagnostics = useStore(workspace.diagnostics);
  const { errors, warnings } = countDiagnostics(diagnostics);
  const test = testStatus(run, (id) => tests.findIndex((t) => t.id === id) + 1);
  return (
    <footer className="status-bar">
      <div className="status-side">
        {views.output ? (
          <button type="button" className="status-item" onClick={() => workspace.showView('output')} title="Show the compiler output" aria-label={`${errors} errors, ${warnings} warnings. Show the compiler output`}>
            <Icon name="error" /> {errors} <Icon name="warning" /> {warnings}
          </button>
        ) : (
          <span className="status-item" title={`${errors} errors, ${warnings} warnings`}>
            <Icon name="error" /> {errors} <Icon name="warning" /> {warnings}
          </span>
        )}
        {views.cases && (
          <button type="button" className={`status-item${test.tone ? ` status-${test.tone}` : ''}`} onClick={() => workspace.showView('cases')} title="Show the test cases">
            <Icon name={test.icon} className={test.icon === 'loading' ? 'spin' : ''} /> {test.text}
          </button>
        )}
      </div>
      <div className="status-side">
        <Clangd workspace={workspace} />
        <Position workspace={workspace} language={language} />
      </div>
    </footer>
  );
}
