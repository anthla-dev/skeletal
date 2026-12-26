import type { ReactNode } from 'react';
import { CLANG } from '../../core/toolchain';
import { VERDICT_LABELS } from '../../core/verdicts';
import { CORE_SLOWDOWN, EXPLORER_HOST } from '../../engine/contract';
import { Table, Topic } from './parts';

function Difference({ what, here, there }: { what: ReactNode; here: ReactNode; there: ReactNode }) {
  return (
    <tr>
      <th scope="row">{what}</th>
      <td>{here}</td>
      <td>{there}</td>
    </tr>
  );
}

export function Codeforces() {
  return (
    <>
      <p>
        <b>Run</b> compiles with Clang for WebAssembly, and Codeforces uses GCC on Windows. Most solutions behave the same on both. These are the differences you are most likely to meet:
      </p>
      <Table head={['What', 'Run', 'Codeforces']}>
        <Difference what="Compiler" here={`${CLANG}, with LLVM’s libc++`} there="GCC 13.2 for C++20 and 14.2 for C++23, in December 2026" />
        <Difference what={<code>&lt;ext/rope&gt;</code>} here={<>Missing. <code>&lt;ext/pb_ds&gt;</code> works.</>} there="Works" />
        <Difference what={<code>size_t</code>} here={<>32 bits, so <code>v.size() * v.size()</code> can overflow</>} there="64 bits" />
        <Difference what="AVX instructions" here={<><code>&lt;immintrin.h&gt;</code> doesn’t compile. The pragmas are ignored.</>} there="Work" />
        <Difference what="Recursion" here="Over a million simple calls, but only 10,000 to 30,000 in a browser from before autumn 2026" there="256 MB of stack" />
        <Difference what="Writing through a null pointer" here="Goes unnoticed" there="Crashes" />
        <Difference
          what="Newer parts of C++23"
          here={<>No <code>&lt;generator&gt;</code>, and no <code>enumerate</code>, <code>chunk</code>, <code>slide</code>, <code>stride</code> or <code>cartesian_product</code> in <code>views</code></>}
          there="All there"
        />
      </Table>
      <p>
        The output can also differ where the C++ standard leaves a choice: the order of an <code>unordered_map</code>, the order of equal elements after <code>sort</code>,
        the numbers that <code>rand()</code>, <code>shuffle</code> and <code>uniform_int_distribution</code> pick, and the text of <code>what()</code>. A solution that depends on these isn’t safe on Codeforces either.
      </p>
      <p><code>long</code> has 32 bits on both, but 64 in the terminal, which runs on Linux. <code>long long</code> has 64 everywhere.</p>

      <Topic id="gcc" title="Check with GCC" />
      <p>
        Press <b>Check with GCC</b> below a case to see what the version on Codeforces makes of it. It gets the same verdicts as <b>Run</b>, except that the time is of native code on half a processor core.
        So Skeletal says <b>{VERDICT_LABELS.TLE}</b> only past {CORE_SLOWDOWN} times the limit, and <b>{VERDICT_LABELS.SLOW}</b> between the limit and that.
      </p>
      <p>
        Your code and the case’s input go to <a href={`https://${EXPLORER_HOST}`}>Compiler Explorer</a> for that, which runs them on Linux. It keeps 32 KB of output and gives a program 200 MB of memory, so a case that needs more of either gets no verdict. It doesn’t say how much memory a program took, and it can’t run interactive problems.
      </p>

      <Topic id="others" title="Other languages and submitting" />
      <p>Skeletal doesn’t do other languages, and it can’t submit for you. Paste your code on Codeforces, or upload the file from <b>Download .cpp</b>.</p>
    </>
  );
}
