import { submitUrl } from '../core/codeforces';
import { downloadName } from '../core/files';
import { LIMITS } from '../core/limits';
import { STANDARDS, isStandard } from '../core/problem';
import { problemFileName } from '../core/problem-file';
import { CLANG } from '../core/toolchain';
import { MOD_KEY } from '../services/platform';
import type { Workspace } from '../services/workspace';
import { useStore } from './hooks/useStore';
import { Icon } from './Icon';
import { bringBack, downloadProblem, openProblem, submit } from './problem-actions';

interface Props {
  workspace: Workspace;
  onImport: () => void;
  onSettings: () => void;
}

export function TitleBar({ workspace, onImport, onSettings }: Props) {
  const problem = useStore(workspace.problem);
  const previous = useStore(workspace.previous);

  return (
    <header className="titlebar">
      <h1 className="unseen">Skeletal</h1>
      <div className="title-group">
        <button type="button" className="tb-button" onClick={workspace.newProblem} title="Start a new problem. Undo brings this one back">
          <Icon name="new-file" />New problem
        </button>
        {previous && (
          <button type="button" className="tb-button" onClick={() => bringBack(workspace)} title={`Bring back ${previous.problem.name.trim() || 'the problem you had before'}`}>
            <Icon name="discard" />Undo
          </button>
        )}
        <button type="button" className="tb-button" onClick={() => openProblem(workspace)} title={`Open a problem saved with Download problem (${MOD_KEY}+O)`}>
          <Icon name="folder-opened" />Open
        </button>
        <button type="button" className="tb-button" onClick={onImport} title="Bring in a problem’s name, limits and samples from Codeforces">
          <Icon name="cloud-download" />Import
        </button>
        <select
          className="std"
          aria-label="C++ standard"
          title={`Compiled by ${CLANG} in your browser`}
          value={problem.std}
          onChange={(e) => isStandard(e.target.value) && workspace.edit({ std: e.target.value })}
        >
          {STANDARDS.map((s) => <option key={s.id} value={s.id}>{s.label}</option>)}
        </select>
        <input
          className="name"
          aria-label="Problem name"
          placeholder="Untitled problem"
          maxLength={LIMITS.nameChars}
          value={problem.name}
          onChange={(e) => workspace.edit({ name: e.target.value })}
        />
        {problem.url && (
          <a className="tb-button" href={problem.url} target="_blank" rel="noreferrer" title="Open the statement on Codeforces">
            <Icon name="link-external" />Statement
          </a>
        )}
        {problem.url && submitUrl(problem.url) && (
          <button type="button" className="tb-button" onClick={() => void submit(workspace)} title="Copy your code and open the submit page on Codeforces, where you paste it">
            <Icon name="send" />Submit
          </button>
        )}
      </div>

      <div className="title-group">
        <button type="button" className="tb-button" onClick={workspace.download} title={`Downloads ${downloadName(problem.name)} (${MOD_KEY}+S)`}>
          <Icon name="desktop-download" />Download .cpp
        </button>
        <button type="button" className="tb-button" onClick={() => downloadProblem(workspace)}
          title={`Downloads ${problemFileName(problem.name)} with the code, cases, files and limits, for Open to bring back (${MOD_KEY}+Shift+S)`}>
          <Icon name="save" />Download problem
        </button>
        <a className="tb-button" href="/docs" target="skeletal-docs" title="Open the documentation">
          <Icon name="book" />Docs
        </a>
        <button type="button" className="tb-button" onClick={onSettings}>
          <Icon name="gear" />Settings
        </button>
      </div>
    </header>
  );
}
