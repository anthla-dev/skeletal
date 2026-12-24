import { INTERACTOR } from '../../core/files';
import { CHECKERS } from '../../core/problem';
import { VERDICT_LABELS } from '../../core/verdicts';
import { InteractionDiagram } from './diagrams';
import { Cpp } from './parts';

const INTERACTOR_CODE = `#include <bits/stdc++.h>
using namespace std;

int main() {
    ifstream input("input.txt");
    int secret;
    input >> secret;
    for (int guess, turn = 0; turn < 20 && cin >> guess; turn++) {
        if (guess == secret) {
            cout << "found" << endl;
            return 0;
        }
        cout << (guess < secret ? "higher" : "lower") << endl;
    }
    cerr << "The number was not found in 20 guesses.\\n";
    return 1;
}
`;

export function Interactive() {
  return (
    <>
      <p>
        In an interactive problem, your program talks to another one. To test one here, you write that other program, the interactor.
        In Settings, set <b>Compare output</b> to <b>{CHECKERS.find((c) => c.id === 'interactive')?.label}</b>, and add a file with that name.
      </p>
      <InteractionDiagram />
      <Cpp name={INTERACTOR} code={INTERACTOR_CODE} />
      <p>This one answers a guessing game. The case’s input is the secret number.</p>
      <ul>
        <li>It finds the case’s input in <code>input.txt</code>, and your answer, if you typed one, in <code>answer.txt</code>.</li>
        <li>It exits with 0 to accept, or with 1 or 2 to reject. If it rejects, the case shows what it printed to <code>cerr</code>.</li>
        <li>It can use <a href="#checkers"><code>testlib.h</code></a>. A Codeforces interactor works as it is, though nothing reads what it writes to <code>tout</code>.</li>
        <li>Both programs must flush after every line, with <code>endl</code> or <code>cout.flush()</code>. If each ends up waiting for the other, the case gets <b>{VERDICT_LABELS.ILE}</b>.</li>
        <li>If the interactor crashes, runs out of time or exits with any other code, the case gets <b>{VERDICT_LABELS.IE}</b>. The fault is in the interactor, not in your solution.</li>
        <li><a href="#stress">Stress tests</a> don’t work with an interactor.</li>
      </ul>
    </>
  );
}
