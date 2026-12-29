import { Component, type ReactNode } from 'react';
import { REPOSITORY } from '../engine/contract';
import { MOD_KEY } from '../services/platform';
import type { Workspace } from '../services/workspace';
import { useEventListener } from './hooks/useEventListener';
import { Icon } from './Icon';
import { downloadProblem } from './problem-actions';

const STACK_LINES = 8;

function describe(error: unknown): string {
  if (!(error instanceof Error)) return String(error);
  const title = `${error.name}: ${error.message}`;
  const stack = (error.stack ?? '').replace(title, '').trim().split('\n').slice(0, STACK_LINES);
  return [title, ...stack.map((line) => line.trim())].join('\n').trim();
}

function Report({ error }: { error: string }) {
  return (
    <>
      <p><a href={`${REPOSITORY}/issues`} target="_blank" rel="noreferrer">Report it on GitHub</a> with this message, so that it can be fixed:</p>
      <pre>{error}</pre>
    </>
  );
}

function RecoveryScreen({ workspace, error, onRetry }: { workspace: Workspace; error: string; onRetry: () => void }) {
  useEventListener(window, 'keydown', (e) => {
    if (!(e.metaKey || e.ctrlKey) || e.key.toLowerCase() !== 's') return;
    e.preventDefault();
    if (e.shiftKey) downloadProblem(workspace);
    else workspace.download();
  });
  return (
    <main className="recovery">
      <div role="alert">
        <h1>Something on this page broke</h1>
        <p>Your code, cases and files are still here. Download the problem first, then try again.</p>
      </div>
      <div className="recovery-actions">
        <button type="button" className="run" autoFocus onClick={() => downloadProblem(workspace)}><Icon name="save" />Download problem</button>
        <button type="button" className="ghost" onClick={workspace.download}>Download .cpp</button>
        <button type="button" className="ghost" onClick={onRetry}>Try again</button>
      </div>
      <p>
        Trying again keeps your work and your settings. It clears the verdicts, closes the extra tabs and puts the panels back where they started.
        If this screen comes back every time, reload the page, which clears everything, and open the file you downloaded with {MOD_KEY}+O.
      </p>
      <Report error={error} />
    </main>
  );
}

export function StartFailure({ error }: { error: unknown }) {
  return (
    <main className="recovery">
      <div role="alert">
        <h1>Skeletal couldn’t start</h1>
        <p>It needs a recent version of Chrome, Edge, Firefox or Safari. If yours is recent, reload the page.</p>
      </div>
      <Report error={describe(error)} />
    </main>
  );
}

interface Props {
  workspace: Workspace;
  children: ReactNode;
}

export class Recovery extends Component<Props, { error: string | null }> {
  state: { error: string | null } = { error: null };

  static getDerivedStateFromError(error: unknown) {
    return { error: describe(error) };
  }

  retry = () => {
    this.props.workspace.recover();
    this.setState({ error: null });
  };

  render() {
    const { error } = this.state;
    if (error === null) return this.props.children;
    return <RecoveryScreen workspace={this.props.workspace} error={error} onRetry={this.retry} />;
  }
}
