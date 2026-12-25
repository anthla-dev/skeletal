import { LIMITS } from '../../core/limits';
import { VERDICT_LABELS } from '../../core/verdicts';
import { Note, Row, Table, Topic } from './parts';
import { REPOSITORY } from './repository';
import { MEASURED } from './timings';
import { SpeedChart } from './SpeedChart';

export function Speed() {
  return (
    <>
      <p>
        Your program runs as WebAssembly, which is often slower than native code. So Skeletal says <b>{VERDICT_LABELS.TLE}</b> only
        past {LIMITS.timeAllowance} times the limit, and <b>{VERDICT_LABELS.SLOW}</b> between the limit and that. The time shown on a case is the real one, in your browser and on your computer.
      </p>
      <SpeedChart />
      <dl className="docs-notes">
        <Note title="What it means">
          A case that is accepted, but slow, can go either way on Codeforces. Compile with <code>g++ -O2</code> in the terminal and run it with <code>time</code> to see how native code does.
        </Note>
        <Note title="How to read it">
          A bar that ends at 1× took as long as native code, and one at 2× took twice as long. None of these takes twice as long, and the allowance of {LIMITS.timeAllowance}× leaves room for programs that do worse.
        </Note>
        <Note title="How it was measured">
          {MEASURED}. The times are medians of 3 rounds of 3 runs. <code>npm run bench</code> repeats it with <a href={`${REPOSITORY}/tree/main/bench/programs`}>the same programs</a>.
        </Note>
      </dl>

      <Topic id="waiting" title="How long a run takes to start" />
      <Table head={['When you press Run', 'Time to the first verdict']}>
        <Row name="The first time ever">The download, about 34 MB, and then about 2 seconds</Row>
        <Row name={<>The first time with <code>try</code>, <code>catch</code> or <code>throw</code></>}>Another 16 MB, for a compiler that handles them</Row>
        <Row name="On a later visit, in the first 2 seconds">About 1.5 seconds, while the compiler starts</Row>
        <Row name="After changing the code">Just over 1 second</Row>
        <Row name="Without changing it">Under 0.1 seconds, because the program is kept</Row>
      </Table>
      <p>These are for a short program and one small case, on the same computer as the chart.</p>
      <p>
        Start your code with <code>#include &lt;bits/stdc++.h&gt;</code>. Skeletal has that header ready, so a build takes about 1 second. With a <code>#define</code> above it, the header is read from the start each time, which takes several seconds.
        Comments and <code>#pragma GCC optimize</code> above it are fine.
      </p>
    </>
  );
}
