import { CHECKER } from '../../core/files';
import { DEFAULT_TAB_SIZE } from '../../core/prefs';
import { CHECKERS } from '../../core/problem';
import { helperTemplate } from '../../core/templates';
import { VERDICT_LABELS } from '../../core/verdicts';
import { Cpp, Table, Topic } from './parts';

export function Checkers() {
  return (
    <>
      <p>
        Some problems have many right answers, such as “print any two numbers whose sum is n”. A checker is a program that decides whether yours is one of them.
        In Settings, set <b>Compare output</b> to <b>{CHECKERS.find((c) => c.id === 'custom')?.label}</b>, and press <b>Make {CHECKER} from an example</b> below it.
      </p>
      <Cpp name={CHECKER} code={helperTemplate(CHECKER, DEFAULT_TAB_SIZE)} />
      <p>
        <code>testlib.h</code> is the library that Codeforces problems use, so a problem’s own checker works here as it is. You don’t have to add the file.
        Interactors and generators can use it too.
      </p>

      <Topic id="checker-files" title="What a checker gets" />
      <Table head={['testlib.h', 'File', 'What is in it']}>
        <tr><th scope="row"><code>inf</code></th><td><code>input.txt</code></td><td>The case’s input</td></tr>
        <tr><th scope="row"><code>ouf</code></th><td><code>output.txt</code></td><td>Everything your program printed</td></tr>
        <tr><th scope="row"><code>ans</code></th><td><code>answer.txt</code></td><td>The case’s answer. You can leave it empty if the checker doesn’t read it.</td></tr>
      </Table>
      <p>
        Without <code>testlib.h</code>, open the files yourself. Their names are also the program’s arguments, in this order.
        What the checker prints to <code>cerr</code> shows on the case if the answer is wrong.
      </p>

      <Topic id="checker-codes" title="How it decides" />
      <Table head={['testlib.h', 'Exit code', 'Verdict']}>
        <tr><th scope="row"><code>_ok</code></th><td>0</td><td>{VERDICT_LABELS.AC}</td></tr>
        <tr><th scope="row"><code>_wa</code>, <code>_pe</code></th><td>1 or 2</td><td>{VERDICT_LABELS.WA}</td></tr>
        <tr><th scope="row"><code>_pc</code>, <code>_points</code></th><td>50 and up, or 7</td><td>{VERDICT_LABELS.WA}, because it is only a part of the points</td></tr>
        <tr><th scope="row"><code>_fail</code></th><td>3, and any other</td><td>{VERDICT_LABELS.IE}. The fault is in the checker or in the answer, not in your solution.</td></tr>
      </Table>
      <p><a href="#stress">Stress tests</a> ask the checker as well, with the output of <code>brute.cpp</code> as the answer.</p>
    </>
  );
}
