import { SOURCE } from '../../core/files';
import { LIMITS } from '../../core/limits';
import { MOD_KEY, TAB_SWITCH } from '../../services/platform';
import { Keys, Row, Table, Topic } from './parts';

export function Start() {
  return (
    <>
      <ol className="docs-steps">
        <li><b>Write your solution</b> in <code>{SOURCE}</code>. A new problem opens with a starting template, which you can change in Settings.</li>
        <li>
          <b>Add the samples.</b> <a href="#import">Import</a> brings them from Codeforces and turns on <b>Test cases</b>. Or turn that on in Settings, paste one into <b>Input</b> and its answer into <b>Expected output</b>,
          and press <b>Add case</b> for the next, up to {LIMITS.maxCases}.
        </li>
        <li><b>Press Run all cases.</b> The first run also downloads the compiler, about 34 MB. Your browser keeps it for next time.</li>
        <li>
          <b>Submit it on Codeforces</b> when every case passes. Paste your code there, or press <b>Download .cpp</b> and upload that file.
        </li>
      </ol>
      <p>
        Skeletal holds one problem at a time and <a href="#privacy">saves nothing</a>. <b>New problem</b> clears the code, the cases, the files and the limits,
        and <b>Undo</b> beside it brings the last problem back, once. Reloading the page clears your settings too.
      </p>

      <Topic id="problem-files" title="Coming back to a problem" />
      <p>
        <Keys>{`${MOD_KEY} + Shift + S`}</Keys> downloads the code, the cases, the files and the limits as one file. <Keys>{`${MOD_KEY} + O`}</Keys> opens that file again later, or on another computer.
        The verdicts aren’t in it, so run the cases again.
      </p>

      <Topic id="keys" title="Keyboard shortcuts" />
      <Table head={['Keys', 'What they do']}>
        <Row name={<Keys>{`${MOD_KEY} + Enter`}</Keys>}>Run every case, with <b>Test cases</b> turned on in Settings</Row>
        <Row name={<Keys>{`${MOD_KEY} + Shift + Enter`}</Keys>}>Run only the cases that didn’t pass</Row>
        <Row name={<Keys>{`${MOD_KEY} + S`}</Keys>}>Download the code as a .cpp file</Row>
        <Row name={<Keys>{`${MOD_KEY} + Shift + S`}</Keys>}>Download the whole problem</Row>
        <Row name={<Keys>{`${MOD_KEY} + O`}</Keys>}>Open a downloaded problem</Row>
        <Row name={<Keys>Ctrl + `</Keys>}>Show or hide the terminal</Row>
        <Row name={<Keys>{`${MOD_KEY} + Shift + B`}</Keys>}>Type your g++ command in the terminal</Row>
        <Row name={<Keys>F12</Keys>}>Go to a definition, with clangd turned on</Row>
        <Row name={<Keys>{TAB_SWITCH}</Keys>}>Make Tab leave the editor instead of indenting, and back</Row>
      </Table>
      <p>In the editor, most VS Code keys work too, such as <Keys>{`${MOD_KEY} + /`}</Keys> to comment out a line.</p>
      <p>
        Everything works without a mouse. Arrow keys move between tabs, files and menu items, and resize a panel when the line beside it has the focus.
        On a tab, Enter opens it, F2 renames it and Delete closes it.
      </p>
    </>
  );
}
