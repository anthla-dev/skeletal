import { useState, type KeyboardEvent } from 'react';
import { caseOf } from '../core/case-text';
import { SOURCE } from '../core/files';
import { LIMITS } from '../core/limits';
import { FileIcon, Icon } from './Icon';
import { RenameInput } from './RenameInput';

interface Props {
  tabs: string[];
  active: string;
  canCreate: boolean;
  title: (name: string) => string;
  check: (name: string, current: string) => string | null;
  onSelect: (name: string) => void;
  onClose: (name: string) => void;
  onNew: () => void;
  onRename: (from: string, to: string) => void;
}

const isFile = (name: string) => name !== SOURCE && !caseOf(name);

function hint(name: string, title: string) {
  if (name === SOURCE) return `${SOURCE}, your solution. The terminal compiles it with g++ ${SOURCE}`;
  return isFile(name) ? `${name}. Double-click to rename` : `${title}. Closing this tab keeps the case`;
}

export function EditorTabs({ tabs, active, canCreate, title, check, onSelect, onClose, onNew, onRename }: Props) {
  const [renaming, setRenaming] = useState<string | null>(null);
  const keys = (name: string) => (e: KeyboardEvent) => {
    if (renaming || e.target !== e.currentTarget) return;
    if (e.key === 'Enter' || e.key === ' ') {
      e.preventDefault();
      onSelect(name);
    } else if (e.key === 'F2' && isFile(name)) setRenaming(name);
    else if (e.key === 'Delete' && name !== SOURCE) onClose(name);
  };
  return (
    <div className="editor-tabs" role="tablist" aria-label="Open files">
      {tabs.map((name, i) => {
        const selected = name === active;
        const shape = [
          !selected && tabs[i + 1] === active && ' before-active',
          !selected && tabs[i - 1] === active && ' after-active',
          !selected && i > 0 && tabs[i - 1] !== active && ' separated',
        ].filter(Boolean).join('');
        return (
          <div
            key={name}
            className={`editor-tab${shape}`}
            role="tab"
            aria-selected={selected}
            tabIndex={selected ? 0 : -1}
            title={hint(name, title(name))}
            onClick={() => onSelect(name)}
            onMouseDown={(e) => {
              if (e.button === 1 && name !== SOURCE) {
                e.preventDefault();
                onClose(name);
              }
            }}
            onDoubleClick={() => isFile(name) && setRenaming(name)}
            onKeyDown={keys(name)}
          >
            <FileIcon name={name} />
            {renaming === name ? (
              <RenameInput
                initial={name}
                label={`New name for ${name}`}
                check={(n) => check(n, name)}
                onCommit={(n) => {
                  setRenaming(null);
                  onRename(name, n);
                }}
                onCancel={() => setRenaming(null)}
              />
            ) : (
              <span className="tab-name">{title(name)}</span>
            )}
            {name !== SOURCE && (
              <button
                type="button"
                className="tab-close"
                title={`${isFile(name) ? 'Delete' : 'Close'} ${title(name)}`}
                aria-label={`${isFile(name) ? 'Delete' : 'Close'} ${title(name)}`}
                onClick={(e) => {
                  e.stopPropagation();
                  onClose(name);
                }}
              >
                <Icon name="close" />
              </button>
            )}
          </div>
        );
      })}
      <div className={`editor-fill${tabs[tabs.length - 1] === active ? ' after-active' : ''}`}>
        <button
          type="button"
          className="area-action"
          onClick={onNew}
          disabled={!canCreate}
          title={canCreate ? 'New file for a test input (in1, in2, …)' : `A problem can have at most ${LIMITS.maxFiles} files`}
          aria-label="New file"
        >
          <Icon name="add" />
        </button>
      </div>
    </div>
  );
}
