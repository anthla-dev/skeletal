import { CHECKER, INTERACTOR } from './files';
import { indentWith, type TabSize } from './prefs';
import type { Checker } from './problem';

const TEMPLATES = {
  [CHECKER]: `#include "testlib.h"

int main(int argc, char* argv[]) {
    registerTestlibCmd(argc, argv);
    int n = inf.readInt();
    int a = ouf.readInt(1, n);
    int b = ouf.readInt(1, n);
    if (a + b != n) quitf(_wa, "%d + %d is not %d", a, b, n);
    quitf(_ok, "%d + %d is %d", a, b, n);
}
`,

  [INTERACTOR]: `#include <bits/stdc++.h>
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
`,
};

export type HelperFile = keyof typeof TEMPLATES;

export const helperTemplate = (name: HelperFile, tabSize: TabSize) => indentWith(TEMPLATES[name], tabSize);

export const helperOf = (checker: Checker): HelperFile | null => (checker === 'interactive' ? INTERACTOR : checker === 'custom' ? CHECKER : null);
