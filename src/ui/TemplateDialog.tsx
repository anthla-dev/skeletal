import { useRef, useState } from 'react';
import { LIMITS } from '../core/limits';
import { defaultTemplate, startingCode } from '../core/prefs';
import type { Workspace } from '../services/workspace';
import { useModal } from './hooks/useModal';
import { useStore } from './hooks/useStore';
import type * as Editors from './widgets/editors.js';

interface Props {
  workspace: Workspace;
  editors: typeof Editors | null;
  open: boolean;
  onClose: () => void;
}

function TemplateForm({ workspace, editors, onClose }: Omit<Props, 'open'>) {
  const prefs = useStore(workspace.prefs);
  const defaultValue = defaultTemplate(prefs.tabSize);
  const [draft, setDraft] = useState(() => startingCode(prefs));
  const tooLong = draft.length > LIMITS.templateChars;

  const apply = () => {
    workspace.updatePrefs({ template: draft === defaultValue ? null : draft });
    onClose();
  };

  return (
    <div className="template-body">
      <header className="settings-head">
        <h2 id="template-title">Starting template</h2>
      </header>
      <p className="settings-note">New problems start with this code until you close or reload the page.</p>
      <div className="template-editor">
        {editors && <editors.TemplateEditor value={draft} prefs={prefs} onChange={setDraft} />}
      </div>
      {tooLong && (
        <p className="template-error" role="alert">
          The template is {draft.length.toLocaleString()} characters. Shorten it to {LIMITS.templateChars.toLocaleString()} or fewer to use it.
        </p>
      )}
      <footer className="template-actions">
        <button type="button" className="ghost" onClick={() => setDraft(defaultValue)} disabled={draft === defaultValue}>
          Restore default
        </button>
        <span className="spacer" />
        <button type="button" className="ghost" onClick={onClose}>Cancel</button>
        <button type="button" className="run" onClick={apply} disabled={tooLong}>Use template</button>
      </footer>
    </div>
  );
}

export function TemplateDialog({ workspace, editors, open, onClose }: Props) {
  const ref = useRef<HTMLDialogElement>(null);
  useModal(ref, open);
  return (
    <dialog ref={ref} className="template-dialog" aria-labelledby="template-title" onClose={onClose}>
      {open && <TemplateForm workspace={workspace} editors={editors} onClose={onClose} />}
    </dialog>
  );
}
