import type { ReactNode } from 'react';
import { INTERACTOR, SOURCE } from '../../core/files';

type Point = [x: number, y: number];

const BOX = { width: 136, height: 48 };

function Box({ at: [x, y], title, detail }: { at: Point; title: string; detail: string }) {
  return (
    <g transform={`translate(${x} ${y})`}>
      <rect width={BOX.width} height={BOX.height} rx="4" />
      <text className="name" x={BOX.width / 2} y="20">{title}</text>
      <text className="detail" x={BOX.width / 2} y="37">{detail}</text>
    </g>
  );
}

function Arrow({ from: [x1, y1], to: [x2, y2] }: { from: Point; to: Point }) {
  const degrees = (Math.atan2(y2 - y1, x2 - x1) * 180) / Math.PI;
  return (
    <>
      <path d={`M${x1} ${y1}L${x2} ${y2}`} />
      <path className="head" d="M1 0L-7 4V-4Z" transform={`translate(${x2} ${y2}) rotate(${degrees})`} />
    </>
  );
}

function Diagram({ label, wide, tall }: { label: string; wide: ReactNode; tall: ReactNode }) {
  return (
    <div className="docs-diagram">
      <svg className="wide" viewBox="0 0 720 140" role="img" aria-label={label}>{wide}</svg>
      <svg className="tall" viewBox="0 0 320 308" role="img" aria-label={label}>{tall}</svg>
    </div>
  );
}

const Solution = ({ at }: { at: Point }) => <Box at={at} title={SOURCE} detail="your solution" />;
const Input = ({ at }: { at: Point }) => <Box at={at} title="input.txt" detail="the case’s input" />;
const Answer = ({ at }: { at: Point }) => <Box at={at} title="answer.txt" detail="your answer, if any" />;
const Interactor = ({ at }: { at: Point }) => <Box at={at} title={INTERACTOR} detail="the judge" />;

export function InteractionDiagram() {
  return (
    <Diagram
      label={`${INTERACTOR} reads the case from input.txt and answer.txt. It and ${SOURCE} read what the other prints. Its exit code is the verdict: 0 accepts, 1 or 2 rejects.`}
      wide={
        <>
          <Input at={[1, 1]} />
          <Answer at={[1, 91]} />
          <Interactor at={[240, 46]} />
          <Solution at={[583, 46]} />
          <Arrow from={[137, 25]} to={[234, 60]} />
          <Arrow from={[137, 115]} to={[234, 80]} />
          <Arrow from={[376, 60]} to={[577, 60]} />
          <Arrow from={[583, 80]} to={[382, 80]} />
          <text className="middle" x="480" y="52">its cout, your cin</text>
          <text className="middle" x="480" y="98">your cout, its cin</text>
          <text className="middle" x="308" y="116">exits with 0 to accept,</text>
          <text className="middle" x="308" y="133">1 or 2 to reject</text>
        </>
      }
      tall={
        <>
          <Input at={[1, 1]} />
          <Answer at={[183, 1]} />
          <Interactor at={[92, 87]} />
          <Solution at={[92, 211]} />
          <Arrow from={[100, 49]} to={[136, 81]} />
          <Arrow from={[220, 49]} to={[184, 81]} />
          <Arrow from={[150, 135]} to={[150, 205]} />
          <Arrow from={[170, 211]} to={[170, 141]} />
          <text className="end" x="140" y="177">its cout, your cin</text>
          <text x="180" y="177">your cout, its cin</text>
          <text className="middle" x="160" y="284">{INTERACTOR} exits with 0 to accept,</text>
          <text className="middle" x="160" y="301">1 or 2 to reject</text>
        </>
      }
    />
  );
}
