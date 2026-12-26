import { useRef, useState, type ClipboardEvent } from 'react';
import { readStatement } from '../engine/statement';
import { bookmarkAddress } from '../services/bookmark';
import { MOD_KEY } from '../services/platform';
import type { Workspace } from '../services/workspace';
import { useModal } from './hooks/useModal';
import { importProblem } from './problem-actions';

interface Props {
  workspace: Workspace;
  open: boolean;
  onClose: () => void;
}

const setAddress = (link: HTMLAnchorElement | null) => link?.setAttribute('href', bookmarkAddress());

function ImportForm({ workspace, onClose }: Omit<Props, 'open'>) {
  const [text, setText] = useState('');
  const [message, setMessage] = useState<string | null>(null);
  const [keepCode, setKeepCode] = useState(() => !workspace.hasDetails());

  const bring = (copied: string) => {
    const statement = readStatement(copied);
    if (!statement) {
      setMessage('Skeletal finds no problem in this text. Copy the whole page of one problem on Codeforces.');
      return false;
    }
    onClose();
    importProblem(workspace, statement, keepCode && workspace.hasCode());
    return true;
  };

  const paste = (e: ClipboardEvent) => {
    if (bring(e.clipboardData.getData('text/plain'))) e.preventDefault();
  };

  return (
    <div className="template-body">
      <header className="settings-head">
        <h2 id="import-title">Import a problem from Codeforces</h2>
      </header>
      <p className="settings-note">This brings the name, the limits and the samples, and turns on Test cases to show them. It never brings code, and nothing runs until you press Run.</p>

      <section className="import-way">
        <h3>With a bookmark</h3>
        <p>
          Drag{' '}
          <a
            ref={setAddress}
            className="bookmark"
            title="Drag this to your bookmarks bar"
            onClick={(e) => {
              e.preventDefault();
              setMessage(`Drag the link to your bookmarks bar, and click it there while a problem is open. ${MOD_KEY}+Shift+B shows the bar.`);
            }}
          >
            Import into Skeletal
          </a>
          {' '}to your bookmarks bar. Then open a problem on Codeforces and click the bookmark. The problem opens here, in a new tab.
        </p>
      </section>

      <section className="import-way">
        <h3>By copying the page</h3>
        <p>Open the problem, press {MOD_KEY}+A and {MOD_KEY}+C there, and paste it here.</p>
        <textarea
          aria-label="Text of the problem’s page"
          rows={5}
          placeholder="Paste here"
          value={text}
          onChange={(e) => {
            setText(e.target.value);
            setMessage(null);
          }}
          onPaste={paste}
        />
        {workspace.hasCode() && (
          <label className="import-keep">
            <input type="checkbox" checked={keepCode} onChange={(e) => setKeepCode(e.target.checked)} />
            Keep the code and files I have now
          </label>
        )}
      </section>

      {message && <p className="template-error" role="alert">{message}</p>}

      <footer className="template-actions">
        <span className="spacer" />
        <button type="button" className="ghost" onClick={onClose}>Cancel</button>
        <button type="button" className="run" onClick={() => bring(text)} disabled={!text.trim()}>Import</button>
      </footer>
    </div>
  );
}

export function ImportDialog({ workspace, open, onClose }: Props) {
  const ref = useRef<HTMLDialogElement>(null);
  useModal(ref, open);
  return (
    <dialog ref={ref} className="template-dialog import-dialog" aria-labelledby="import-title" onClose={onClose}>
      {open && <ImportForm workspace={workspace} onClose={onClose} />}
    </dialog>
  );
}
