import { compileCommand, defaultPrefs } from '../../core/prefs';
import { CODEFORCES_GCC, EXPLORER_HOST, GCC } from '../../engine/contract';
import { DEFAULT_FONT_SIZE, MOD_KEY } from '../../services/platform';
import { Command, Keys, Row, Table, Topic } from './parts';

const DEFAULT_COMMAND = compileCommand(defaultPrefs(DEFAULT_FONT_SIZE));

const SESSION = [
  '-1294967296',
  "main.cpp:11:13: runtime error: signed integer overflow: 1000000000 + 2000000000 cannot be represented in type 'int'",
].join('\n');

export function Terminal() {
  return (
    <>
      <p>
        <code>g++</code> in the terminal is the real one: GCC {GCC.version}, running on <a href={`https://${EXPLORER_HOST}`}>Compiler Explorer</a>.
        That site gets <a href="#sent">the code you compile there</a>. Use it for its warnings, and for checks that find bugs <b>Run</b> can’t see.
        Here it finds a sum too big for an <code>int</code>:
      </p>
      <pre className="docs-session"><b>$</b> ./main &lt; in1{`\n${SESSION}`}</pre>

      <Topic id="command" title="Your g++ command" />
      <p>
        <Keys>{`${MOD_KEY} + Shift + B`}</Keys>, or <b>g++</b> at the top of the panel, types your g++ command at the prompt.
        {' '}<b>Test in1</b> beside it types the command that runs your program on the file <code>in1</code>, which you add with <b>+</b> beside the editor tabs.
        Enter runs either one. Press <b>g++</b> and then <b>Test in1</b> to get both on one line.
      </p>
      <p>You can change the command in Settings, and end it with <code>&amp;&amp; ./main &lt; in1</code> to compile and test in one go. This is the default:</p>
      <Command code={DEFAULT_COMMAND} />
      <Table head={['Flag', 'What it does']}>
        <Row name={<code>-std=c++20</code>}>Picks the C++ version. It doesn’t follow the C++20 or C++23 choice beside the problem’s name.</Row>
        <Row name={<code>-O2</code>}>Optimizes, as Codeforces does. Without it, g++ misses some variables that are used before they are set.</Row>
        <Row name={<code>-Wall -Wextra</code>}>Warn about likely mistakes, such as a variable that is never set, or an <code>int</code> compared with <code>v.size()</code>.</Row>
        <Row name={<code>-Wshadow</code>}>Warns when a variable hides another one with the same name.</Row>
        <Row name={<code>-DLOCAL</code>}>Defines <code>LOCAL</code>, so code inside <code>#ifdef LOCAL</code> runs here but not on Codeforces.</Row>
        <Row name={<code>-D_GLIBCXX_DEBUG</code>}>Checks how you use the standard library: <code>v[n]</code> past the end, a sort that compares with <code>&lt;=</code>, <code>front()</code> of an empty queue.</Row>
        <Row name={<code>-fsanitize=address</code>}>Stops at a read or write outside an array, or in memory already freed.</Row>
        <Row name={<code>-fsanitize=undefined</code>}>Reports <code>int</code> overflow, shifts that are too long, and indexes outside a fixed-size array.</Row>
        <Row name={<code>-g</code>}>Adds line numbers to those reports.</Row>
      </Table>
      <p>Adding <code>-Wconversion</code> also catches a <code>long long</code> stored in an <code>int</code>.</p>

      <Topic id="commands" title="Commands" />
      <Table head={['Command', 'What it does']}>
        <Row name={<code>g++ main.cpp -o main</code>}>Compiles a file. The files it includes go with it.</Row>
        <Row name={<code>g++-13</code>}>The same with GCC {CODEFORCES_GCC['c++20'].version}, which Codeforces has for C++20. <code>g++-14</code> is its {CODEFORCES_GCC['c++23'].version} for C++23.</Row>
        <Row name={<code>./main &lt; in1</code>}>Runs the program on the file <code>in1</code></Row>
        <Row name={<code>./main &lt; in1 &gt; out1</code>}>Writes what it prints to the file <code>out1</code>. <code>&gt;&gt;</code> adds to the end instead.</Row>
        <Row name={<code>./main</code>}>Asks for the input first. <Keys>Ctrl + D</Keys> sends it, and <Keys>Ctrl + C</Keys> gives up.</Row>
        <Row name={<code>time ./main &lt; in1</code>}>Also shows how long the program took</Row>
        <Row name={<code>code in2</code>}>Opens a file in the editor, and makes it if there is none</Row>
        <Row name={<code>ls</code>}>Lists your files and compiled programs</Row>
        <Row name={<><code>cat in1</code>, <code>rm in1</code></>}>Prints or deletes a file</Row>
        <Row name={<code>echo 5 &gt; in2</code>}>Writes a line to a file</Row>
        <Row name={<><code>clear</code>, <code>help</code></>}>Clears the screen, or lists the commands</Row>
      </Table>
      <p>Join commands with <code>&amp;&amp;</code> or <code>;</code>. Pipes don’t work. The up arrow brings back earlier commands, and Tab completes names.</p>

      <Topic id="terminal-limits" title="What to watch for" />
      <ul>
        <li>The default flags are for finding mistakes, not for speed. Typical programs took about 4 times as long as with <code>-O2</code> alone, and one took 135 times as long. Use small inputs here, and <b>Run</b> for big ones.</li>
        <li>They also use more stack. With 8 MB of it, a DFS overflowed at about 11,000 calls, which Codeforces allows.</li>
        <li>A program is stopped after 20 seconds, 32 KB of output or 200 MB of memory. It gets half a processor core, so it can take twice as long as on a whole one. Those are Compiler Explorer’s limits.</li>
        <li>The program can’t wait for more input while it runs, so interactive problems don’t work here.</li>
      </ul>
    </>
  );
}
