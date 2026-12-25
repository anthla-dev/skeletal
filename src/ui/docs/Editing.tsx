import { SOURCE } from '../../core/files';
import { Topic } from './parts';

export function Editing() {
  return (
    <>
      <p>The editor is Monaco, the one inside VS Code, with VS Code’s colors and most of its keys.</p>

      <Topic id="files" title="Files" />
      <p>
        <b>+</b> beside the editor tabs adds a test input, named <code>in1</code>, <code>in2</code> and so on, which the terminal can read.
        Double-click a tab to rename it. The <b>Explorer</b> on the left lists every file.
      </p>
      <p>Closing a tab deletes its file. If there is something in it, Skeletal asks first. <code>{SOURCE}</code> can’t be closed.</p>
      <p>
        Code can use the other files too. <code>#include &quot;lib.h&quot;</code> finds <code>lib.h</code> in the Explorer, with <b>Run</b> and in the terminal.
        Codeforces takes only one file, so paste a header’s code into <code>{SOURCE}</code> before you submit.
      </p>
      <p>
        A large test case opens here too, in a tab such as <b>Case 1 input</b>. What you change there changes the case, and closing the tab keeps it.
      </p>

      <Topic id="checks" title="Errors as you type" />
      <p>
        Clang checks <code>{SOURCE}</code> half a second after you stop typing and underlines what it finds, in the files it includes too. It doesn’t check other files.
        The first check downloads the compiler, if you haven’t run anything yet. Checks wait while cases run, so they don’t affect the times.
      </p>

      <Topic id="clangd" title="Completions with clangd" />
      <p>
        <b>Code intelligence with clangd</b>, in Settings, adds real completions, hovers, parameter hints and <b>Go to Definition</b> in <code>{SOURCE}</code>.
        It is off at first because it is heavy: it downloads 14 MB, uses a few hundred MB of memory, and takes about 20 seconds to start.
        Cases run slower until about 15 seconds after that. Settings says when it is ready, or why it stopped.
      </p>

      <Topic id="layout" title="Panels and settings" />
      <p>
        Drag a panel’s tab to move it to the left, the right or the bottom, or right-click it. The arrow on a panel folds it away, and Settings can turn it off.
        With the Explorer off, every file has a tab. Settings also has the tab size, the font size, the minimap, the starting template and your g++ command.
        They all go back to the defaults when you reload the page.
      </p>
    </>
  );
}
