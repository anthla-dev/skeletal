import type { ReactNode } from 'react';
import { MOD_KEY } from '../../services/platform';
import { Cpp, Keys, Topic } from './parts';
import { REPOSITORY } from './repository';

const DEBUG_CODE = `#ifdef LOCAL
    cerr << "x = " << x << endl;
#endif
`;

function Question({ id, title, children }: { id: string; title: string; children: ReactNode }) {
  return (
    <div className="docs-question">
      <Topic id={id} title={title} />
      {children}
    </div>
  );
}

export function Questions() {
  return (
    <>
      <Question id="passes-here" title="Why does my code pass here but fail on Codeforces?">
        <p>
          Codeforces has tests you haven’t tried. A <a href="#stress">stress test</a> often finds a small one that breaks your code.
          If it is a test you can see, add it as a case. If that passes too, run it in the terminal with your g++ command, which finds mistakes that only some compilers forgive.
        </p>
      </Question>
      <Question id="fails-here" title="Why does my code fail here but pass on Codeforces?">
        <p>
          Usually because of one of <a href="#codeforces">these differences</a>: <code>size_t</code> overflowing at 32 bits, or a header that only GCC has.
          Press <a href="#gcc">Check with GCC</a> below the case to find out.
        </p>
      </Question>
      <Question id="private" title="Does anyone see my code?">
        <p>Not from <b>Run</b>, which works inside your browser. The terminal and <b>Check with GCC</b> are different: they send your code to Compiler Explorer. See <a href="#sent">what leaves your computer</a>.</p>
      </Question>
      <Question id="slow-start" title="Why is the first run so slow?">
        <p>It downloads the C++ compiler, about 34 MB. Your browser keeps it, so later runs start in <a href="#waiting">a second or two</a>.</p>
      </Question>
      <Question id="connection" title="Does it work without internet?">
        <p>Yes, once you’ve run something. Only the terminal and <b>Check with GCC</b> need a connection. See <a href="#offline">what stays in your browser</a>.</p>
      </Question>
      <Question id="times" title="Are the times the same as on Codeforces?">
        <p>No. They are what your program took as WebAssembly on your own computer. <a href="#speed">The chart</a> shows how that compares with native code.</p>
      </Question>
      <Question id="debug" title="How do I print debug output that Codeforces won’t see?">
        <p>Put it inside <code>#ifdef LOCAL</code>:</p>
        <Cpp code={DEBUG_CODE} />
        <p>Your g++ command in the terminal defines <code>LOCAL</code>, and Codeforces doesn’t. <b>Run</b> doesn’t either. Like Codeforces, it defines <code>ONLINE_JUDGE</code>.</p>
      </Question>
      <Question id="assert" title="Why does the terminal say that assert was not declared?">
        <p>GCC 16 took <code>assert</code> out of <code>&lt;bits/stdc++.h&gt;</code>. Add <code>#include &lt;cassert&gt;</code>. <b>Run</b> and Codeforces don’t need it.</p>
      </Question>
      <Question id="saved" title="Is my work saved?">
        <p>No. It lasts until you close or reload the page, and your browser asks first. <Keys>{`${MOD_KEY} + Shift + S`}</Keys> keeps all of it <a href="#problem-files">in one file</a>, which <Keys>{`${MOD_KEY} + O`}</Keys> brings back.</p>
      </Question>
      <Question id="broke" title="What do I do when it says that something broke?">
        <p>
          Press <b>Download problem</b> first, then <b>Try again</b>. That keeps your code, cases, files and settings, and clears the verdicts.
          The message on that screen says what went wrong, so please <a href="#report">report it</a>.
        </p>
      </Question>
      <Question id="browsers" title="Which browsers does it work in?">
        <p>
          Recent versions of Chrome, Edge, Firefox and Safari. Every change is tested in Chrome, Firefox and WebKit, the engine inside Safari.
          In a version from before autumn 2026, <a href="#codeforces">recursion can’t go as deep</a>. The editor is made for a computer screen, not a phone.
        </p>
      </Question>
      <Question id="how" title="How can a browser run C++?">
        <p>
          The Clang compiler has itself been compiled to WebAssembly, which browsers run at close to native speed. It turns your code into WebAssembly too, and each case runs in its own worker.
          {' '}<a href={`${REPOSITORY}/blob/main/docs/how-it-works.md`}>How it works</a> goes into detail.
        </p>
      </Question>
      <Question id="report" title="Where do I report a problem?">
        <p>On <a href={`${REPOSITORY}/issues`}>GitHub</a>. Skeletal is open source, under the MIT license.</p>
      </Question>
    </>
  );
}
