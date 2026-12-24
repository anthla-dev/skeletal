import { useMemo, useRef, useState, type KeyboardEvent } from 'react';
import { insertText, isLarge, preview } from '../core/case-text';
import { formatBytes } from '../core/format';
import { LIMITS } from '../core/limits';
import { useEventListener } from './hooks/useEventListener';

interface Props {
  label: string;
  text: string;
  placeholder?: string;
  onChange: (text: string) => void;
  onOpen: () => void;
}

interface BoxProps extends Omit<Props, 'onOpen'> {
  autoFocus: boolean;
  onLeave: () => void;
}

interface PreviewProps extends Omit<Props, 'placeholder' | 'onChange'> {
  autoFocus: boolean;
  onClear: () => void;
  onUndo: () => void;
}

type LastEdit = { by: 'typing' } | { by: 'reset' } | { by: 'paste'; before: string; after: string };

const TYPED_CHARS = 100;

function rowsFor(text: string) {
  const lines = text.split('\n').length;
  return Math.min(10, Math.max(2, lines));
}

function TextBox({ label, text, placeholder, autoFocus, onChange, onLeave }: BoxProps) {
  const ref = useRef<HTMLTextAreaElement>(null);
  useEventListener(ref, 'beforeinput', (e) => {
    const box = ref.current;
    if (!box || !e.data || e.data.length <= TYPED_CHARS) return;
    const next = insertText(box.value, box.selectionStart, box.selectionEnd, e.data);
    if (!isLarge(next)) return;
    e.preventDefault();
    onChange(next);
  });
  return (
    <label className="case-text">
      <span>{label}</span>
      <textarea
        ref={ref}
        spellCheck={false}
        rows={rowsFor(text)}
        value={text}
        placeholder={placeholder}
        maxLength={LIMITS.caseChars}
        autoFocus={autoFocus}
        onChange={(e) => onChange(e.target.value)}
        onBlur={onLeave}
      />
    </label>
  );
}

function LargeText({ label, text, autoFocus, onOpen, onClear, onUndo }: PreviewProps) {
  const { head, lines } = useMemo(() => preview(text), [text]);
  const full = text.length >= LIMITS.caseChars;
  const keys = (e: KeyboardEvent) => {
    if (!(e.ctrlKey || e.metaKey) || e.shiftKey || e.altKey || e.key.toLowerCase() !== 'z') return;
    e.preventDefault();
    onUndo();
  };
  return (
    <div className="case-text" role="group" aria-label={label} onKeyDown={keys}>
      <span>{label}</span>
      <pre>{head.join('\n')}{lines > head.length && '\n…'}</pre>
      <div className="case-size">
        <span className={full ? 'full' : undefined} role="status">
          {lines.toLocaleString()} {lines === 1 ? 'line' : 'lines'}, {formatBytes(text.length)}
          {full && ', the most a case can hold. Anything past that was left out.'}
        </span>
        <div>
          <button type="button" className="ghost" autoFocus={autoFocus} onClick={onOpen}>Open in editor</button>
          <button type="button" className="ghost" onClick={onClear}>Clear</button>
        </div>
      </div>
    </div>
  );
}

export function CaseText({ label, text, placeholder, onChange, onOpen }: Props) {
  const [last, setLast] = useState<LastEdit | null>(null);

  const edit = (next: string) => {
    setLast(next.length - text.length > TYPED_CHARS ? { by: 'paste', before: text, after: next } : { by: 'typing' });
    onChange(next);
  };

  const reset = (next: string) => {
    setLast({ by: 'reset' });
    onChange(next);
  };

  if (isLarge(text) && last?.by !== 'typing') {
    return (
      <LargeText
        label={label}
        text={text}
        autoFocus={last?.by === 'paste'}
        onOpen={onOpen}
        onClear={() => reset('')}
        onUndo={() => last?.by === 'paste' && last.after === text && reset(last.before)}
      />
    );
  }
  return (
    <TextBox
      label={label}
      text={text}
      placeholder={placeholder}
      autoFocus={last?.by === 'reset'}
      onChange={edit}
      onLeave={() => setLast(null)}
    />
  );
}
