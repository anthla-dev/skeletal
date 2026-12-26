import type { DiffWindow } from '../engine/contract';

export function DiffView({ diff }: { diff: DiffWindow }) {
  const rows = diff.rows;
  if (!rows.length) return null;
  return (
    <div className="diff" role="table" aria-label="Expected output beside your output">
      <div className="diff-head" role="row">
        <span role="columnheader" aria-colspan={2}>Expected</span>
        <span role="columnheader" aria-colspan={2}>Your output</span>
      </div>
      {rows.map((r, i) => (
        <div
          key={i}
          role="row"
          className={`diff-row${r.differs ? ' differs' : ''}${r.anchor ? ' anchor' : ''}`}
        >
          <span role="cell" className="ln">{r.expectedNo ?? ''}</span>
          <code role="cell" className="cell">{r.expected ?? <em className="none">no line</em>}</code>
          <span role="cell" className="ln">{r.actualNo ?? ''}</span>
          <code role="cell" className="cell">{r.actual ?? <em className="none">no line</em>}</code>
        </div>
      ))}
      <div className="diff-foot">
        Around the first mismatch. Expected has {diff.expectedLines} lines, yours has {diff.actualLines}.
      </div>
    </div>
  );
}
