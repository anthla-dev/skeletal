import { useRef, useState } from 'react';
import { hasFile } from '../core/files';
import { DEFAULT_VIEWS, VIEWS, defaultLayout, sameLayout, sameViews, withViews, type ViewId } from '../core/layout';
import { LIMITS } from '../core/limits';
import { FONT_SIZE, TAB_SIZES, samePrefs } from '../core/prefs';
import { CHECKERS, isChecker, settingsAreDefault } from '../core/problem';
import { helperOf } from '../core/templates';
import { DEFAULT_COMPILE_COMMAND } from '../engine/contract';
import { DEFAULT_FONT_SIZE, MOD_KEY } from '../services/platform';
import { DEFAULT_PREFS, type Workspace } from '../services/workspace';
import { useModal } from './hooks/useModal';
import { useStore } from './hooks/useStore';

interface NumberFieldProps {
  id: string;
  value: number;
  min: number;
  max: number;
  step: number | 'any';
  unit?: string;
  wide?: boolean;
  onCommit: (value: number) => void;
}

function NumberField({ id, value, min, max, step, unit, wide, onCommit }: NumberFieldProps) {
  const [draft, setDraft] = useState(String(value));
  const [shown, setShown] = useState(value);
  if (value !== shown) {
    setShown(value);
    setDraft(String(value));
  }
  const valid = (n: number) => Number.isFinite(n) && n >= min && n <= max;
  return (
    <span className="field">
      <input
        id={id}
        className={wide ? 'wide' : undefined}
        type="number"
        min={min}
        max={max}
        step={step}
        value={draft}
        aria-invalid={!valid(Number(draft)) || draft.trim() === ''}
        onChange={(e) => {
          setDraft(e.target.value);
          const n = Number(e.target.value);
          if (e.target.value.trim() !== '' && valid(n)) onCommit(n);
        }}
        onBlur={() => setDraft(String(value))}
      />
      {unit && <span className="unit">{unit}</span>}
    </span>
  );
}

function clangdNote({ state, message }: ReturnType<Workspace['intelligence']['get']>): string {
  if (state === 'ready') return 'clangd is ready.';
  if (state === 'failed') return `clangd stopped. Turn it off and on again to restart it. What went wrong: ${message ?? 'unknown error'}`;
  return 'clangd is starting. It downloads 14 MB the first time and then takes about 20 s to read the standard headers. Runs are slower until about 15 s after that.';
}

interface Props {
  workspace: Workspace;
  open: boolean;
  onEditTemplate: () => void;
  onClose: () => void;
}

const VIEW_SWITCHES: Record<ViewId, string> = {
  files: 'Explorer: your files in a list (without it, every file has a tab)',
  cases: 'Test cases: run your code against each case',
  output: 'Output: the compiler’s warnings and errors from Run',
  terminal: 'Terminal: compile and run your code with commands',
};

function GroupHead({ id, title, isDefault, onReset, what }: { id: string; title: string; isDefault: boolean; onReset: () => void; what: string }) {
  return (
    <div className="group-head">
      <h3 id={id}>{title}</h3>
      <button
        type="button"
        className="link-button"
        onClick={onReset}
        disabled={isDefault}
        title={isDefault ? `The ${what} are already the defaults` : `Put the ${what} back to the defaults`}
        aria-label={`Reset to defaults: the ${what}`}
      >
        Reset to defaults
      </button>
    </div>
  );
}

export function SettingsDialog({ workspace, open, onEditTemplate, onClose }: Props) {
  const ref = useRef<HTMLDialogElement>(null);
  const problem = useStore(workspace.problem);
  const prefs = useStore(workspace.prefs);
  const layout = useStore(workspace.layout);
  const views = useStore(workspace.views);
  const clangd = useStore(workspace.intelligence);
  useModal(ref, open);

  const helper = helperOf(problem.checker);
  const onProblemChange = workspace.edit;
  const onPrefsChange = workspace.updatePrefs;
  const resetEditor = () => {
    const custom = [prefs.template !== null && 'template', prefs.compileCommand?.trim() && 'g++ command'].filter(Boolean).join(' and ');
    if (custom && !confirm(`Reset the editor settings? This discards your custom ${custom}.`)) return;
    workspace.updatePrefs(DEFAULT_PREFS);
  };

  return (
    <dialog
      ref={ref}
      className="settings"
      aria-labelledby="settings-title"
      onClose={onClose}
      onClick={(e) => {
        if (e.target === e.currentTarget) onClose();
      }}
    >
      <div className="settings-body">
        <header className="settings-head">
          <h2 id="settings-title">Settings</h2>
          <button type="button" className="ghost" onClick={onClose}>Done</button>
        </header>
        <p className="settings-note">Settings last until you close or reload the page.</p>

        <section className="settings-group" aria-labelledby="settings-problem">
          <GroupHead id="settings-problem" title="This problem" isDefault={settingsAreDefault(problem)} onReset={workspace.resetSettings} what="limits and output check" />
          <p className="settings-note">Time limit up to {LIMITS.maxTimeMs.toLocaleString()} ms, memory limit up to {LIMITS.maxMemoryMb} MB.</p>
          <div className="fields">
            <label htmlFor="set-time">Time limit</label>
            <NumberField id="set-time" value={problem.timeLimitMs} min={LIMITS.minTimeMs} max={LIMITS.maxTimeMs} step={100} unit="ms"
              onCommit={(timeLimitMs) => onProblemChange({ timeLimitMs })} />
            <label htmlFor="set-memory">Memory limit</label>
            <NumberField id="set-memory" value={problem.memoryLimitMb} min={LIMITS.minMemoryMb} max={LIMITS.maxMemoryMb} step={16} unit="MB"
              onCommit={(memoryLimitMb) => onProblemChange({ memoryLimitMb })} />
            <label htmlFor="set-compare">Compare output</label>
            <select id="set-compare" value={problem.checker}
              onChange={(e) => isChecker(e.target.value) && onProblemChange({ checker: e.target.value })}>
              {CHECKERS.map((c) => <option key={c.id} value={c.id}>{c.label}</option>)}
            </select>
            {helper && !hasFile(problem.files, helper) && (
              <>
                <span />
                <button
                  type="button"
                  className="link-button"
                  onClick={() => {
                    if (workspace.makeFiles([helper])) onClose();
                    else alert(`A problem can have at most ${LIMITS.maxFiles} files. Delete one first.`);
                  }}
                >
                  Make {helper} from an example
                </button>
              </>
            )}
            {problem.checker === 'float' && (
              <>
                <label htmlFor="set-eps">Tolerance</label>
                <NumberField id="set-eps" value={problem.eps} min={0} max={1} step="any" wide
                  onCommit={(eps) => onProblemChange({ eps })} />
              </>
            )}
          </div>
        </section>

        <section className="settings-group" aria-labelledby="settings-editor">
          <GroupHead id="settings-editor" title="Editor" isDefault={samePrefs(prefs, DEFAULT_PREFS)} onReset={resetEditor} what="editor settings" />
          <p className="settings-note">The defaults are VS Code’s, except for autocomplete, the minimap and the tab size.</p>
          <label className="check">
            <input type="checkbox" checked={prefs.autocomplete}
              onChange={(e) => onPrefsChange({ autocomplete: e.target.checked })} />
            Autocomplete suggestions while typing
          </label>
          <label className="check">
            <input type="checkbox" checked={prefs.autoClose}
              onChange={(e) => onPrefsChange({ autoClose: e.target.checked })} />
            Close brackets and quotes automatically
          </label>
          <label className="check">
            <input type="checkbox" checked={prefs.minimap}
              onChange={(e) => onPrefsChange({ minimap: e.target.checked })} />
            Show the minimap beside the code
          </label>
          <label className="check">
            <input type="checkbox" checked={prefs.squiggles}
              onChange={(e) => onPrefsChange({ squiggles: e.target.checked })} />
            Underline errors and warnings as you type
          </label>
          <label className="check">
            <input type="checkbox" checked={prefs.clangd}
              onChange={(e) => onPrefsChange({ clangd: e.target.checked })} />
            Code intelligence with clangd: completions, hover and go to definition
          </label>
          {prefs.clangd && <p className="settings-note" role="status">{clangdNote(clangd)}</p>}
          <div className="fields">
            <span className="field-label" id="set-tab-label">Tab size</span>
            <div className="choices" role="radiogroup" aria-labelledby="set-tab-label">
              {TAB_SIZES.map((n) => (
                <label key={n}>
                  <input type="radio" name="tab-size" checked={prefs.tabSize === n}
                    onChange={() => onPrefsChange({ tabSize: n })} />
                  {n} spaces
                </label>
              ))}
            </div>
            <label htmlFor="set-font">Font size</label>
            <NumberField id="set-font" value={prefs.fontSize} min={FONT_SIZE.min} max={FONT_SIZE.max} step={1}
              unit={prefs.fontSize === DEFAULT_FONT_SIZE ? 'px, default' : 'px'}
              onCommit={(fontSize) => onPrefsChange({ fontSize })} />
            <span className="field-label">Starting template</span>
            <span className="field">
              <button type="button" className="ghost" onClick={onEditTemplate}>Edit template</button>
              <span className="unit">{prefs.template === null ? 'Default' : 'Custom'}</span>
            </span>
            <label htmlFor="set-command" className="field-top">g++ command</label>
            <span className="field-stack">
              <textarea id="set-command" rows={5} spellCheck={false} maxLength={LIMITS.commandChars}
                placeholder={DEFAULT_COMPILE_COMMAND} value={prefs.compileCommand ?? DEFAULT_COMPILE_COMMAND}
                onChange={(e) => onPrefsChange({ compileCommand: e.target.value === DEFAULT_COMPILE_COMMAND ? null : e.target.value })} />
              <span className="unit">{MOD_KEY}+Shift+B types this in the terminal, on one line. Press Enter there to run it.</span>
            </span>
          </div>
        </section>

        <section className="settings-group" aria-labelledby="settings-layout">
          <GroupHead id="settings-layout" title="Panels" isDefault={sameViews(views, DEFAULT_VIEWS) && sameLayout(layout, withViews(defaultLayout(window.innerWidth), DEFAULT_VIEWS))}
            onReset={workspace.resetPanels} what="panels and their layout" />
          <p className="settings-note">
            Turn on the panels you use; the editor always stays.
            Drag a panel’s tab to move it between the left, right and bottom, or right-click it. The arrow on each one folds it away.
          </p>
          {VIEWS.map((view) => (
            <label key={view} className="check">
              <input type="checkbox" checked={views[view]} onChange={(e) => workspace.setViewEnabled(view, e.target.checked)} />
              {VIEW_SWITCHES[view]}
            </label>
          ))}
        </section>
      </div>
    </dialog>
  );
}
