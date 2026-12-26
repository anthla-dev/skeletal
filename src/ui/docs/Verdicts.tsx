import type { ReactNode } from 'react';
import { formatBytes } from '../../core/format';
import { LIMITS } from '../../core/limits';
import { CHECKERS, DEFAULT_SETTINGS, type Checker } from '../../core/problem';
import type { CaseState } from '../../core/run';
import { VERDICT_LABELS, verdictTone, type Verdict } from '../../core/verdicts';
import { CaseCard } from '../CaseCard';
import { Row, Table, Topic } from './parts';

const COMPARISONS: Record<Checker, ReactNode> = {
  tokens: 'The same words and numbers come in the same order, however they are spaced. This is the default.',
  'tokens_ci': 'As above, but YES and yes count as the same.',
  float: <>Numbers may be off by the tolerance, as an absolute or a relative error. It starts at {DEFAULT_SETTINGS.eps.toFixed(6)}. Everything else must match.</>,
  lines: 'Every line matches, apart from spaces at the end of a line and empty lines at the end.',
  exact: 'The output is identical, down to the last space and newline.',
  custom: <>Your own checker accepts it. Use this when a problem has many right answers. See <a href="#checkers">Checkers</a>.</>,
  interactive: <>Your own interactor accepts it. See <a href="#interactive">Interactive problems</a>.</>,
};

export const WRONG_ANSWER = {
  input: '3\n4 7\n10 5\n6 6',
  expected: '11\n15\n12',
  printed: '11\n5\n12\n',
  checkMessage: "2nd token differs: expected '15', found '5'",
  diff: {
    rows: [
      { expectedNo: 1, expected: '11', actualNo: 1, actual: '11', differs: false, anchor: false },
      { expectedNo: 2, expected: '15', actualNo: 2, actual: '5', differs: true, anchor: true },
      { expectedNo: 3, expected: '12', actualNo: 3, actual: '12', differs: false, anchor: false },
    ],
    expectedLines: 3,
    actualLines: 3,
  },
};

const EXAMPLE: CaseState = {
  status: 'done',
  result: { id: 'example', verdict: 'WA', reason: '', checkMessage: WRONG_ANSWER.checkMessage, timeMs: 15, memoryKb: 1792, diff: WRONG_ANSWER.diff },
};

const ignore = () => {};

const Label = ({ of }: { of: Verdict }) => <span className={`docs-verdict tone-${verdictTone(of)}`}>{VERDICT_LABELS[of]}</span>;

export function Verdicts() {
  return (
    <>
      <p>
        A case passes when your program prints what its <b>Expected output</b> says. Leave that empty to just run the case.
        {' '}<b>Use as expected output</b> then copies what was printed into it.
      </p>
      <p>The first verdict in this list that fits is the one you get:</p>
      <Table head={['Verdict', 'When']}>
        <Row name={<Label of="CE" />}>The code doesn’t compile, so no case runs. <b>Output</b>, once you turn it on in Settings, shows the compiler’s messages.</Row>
        <Row name={<Label of="TLE" />}>It ran for more than {LIMITS.timeAllowance} times the time limit. Skeletal stops it {LIMITS.graceMs} ms after that.</Row>
        <Row name={<Label of="OLE" />}>It printed more than {formatBytes(LIMITS.outputBytes)}.</Row>
        <Row name={<Label of="MLE" />}>It went over the memory limit, or an allocation failed. Global arrays too big for the limit get this before anything runs.</Row>
        <Row name={<Label of="RE" />}>It crashed or returned a non-zero exit code. The reason says why, such as a division by zero, a failed assert or a stack overflow. Below it are links to the line that crashed and the lines that called it. Safari only knows the function.</Row>
        <Row name={<Label of="RAN" />}>There is no expected output to compare with.</Row>
        <Row name={<Label of="WA" />}>The output doesn’t match. Skeletal shows the lines around the first difference.</Row>
        <Row name={<Label of="SLOW" />}>The output matches, but it ran for longer than the time limit. It may still be fast enough on Codeforces. See <a href="#speed">Speed</a>.</Row>
        <Row name={<Label of="AC" />}>The output matches.</Row>
      </Table>
      <p>
        After the first case that takes too long, Skeletal runs your program again for up to three seconds and notes where it is. Links below the verdict then show the lines that took the most time. That works for every problem except interactive ones.
      </p>
      <p>
        A case shows <Label of="SKIP" /> if you press <b>Stop</b> before it finishes, or if the run has already taken {LIMITS.runBudgetMs / 60_000} minutes when its turn comes.
      </p>
      <figure className="docs-specimen">
        <div inert>
          <CaseCard ref={null} index={0} test={{ id: 'example', input: WRONG_ANSWER.input, expected: WRONG_ANSWER.expected }} state={EXAMPLE} canRemove={false}
            checker="tokens" std="c++23" onChange={ignore} onOpen={ignore} onRemove={ignore} onRun={ignore} onJump={ignore} onUseOutput={ignore} onAskGcc={ignore} onCancelGcc={ignore} />
        </div>
        <figcaption>A wrong answer. The sentence names the first difference, and the table shows the lines around it.</figcaption>
      </figure>

      <Topic id="comparing" title="How output is compared" />
      <p>Choose this for each problem in Settings, under <b>Compare output</b>.</p>
      <Table head={['Setting', 'A case passes when']}>
        {CHECKERS.map(({ id, label }) => <Row key={id} name={label}>{COMPARISONS[id]}</Row>)}
      </Table>
    </>
  );
}
