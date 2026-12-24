import { EXPLORER_HOST } from '../../core/explorer';
import { Row, Table, Topic } from './parts';
import { REPOSITORY } from './repository';

export function Privacy() {
  return (
    <>
      <p>
        Skeletal saves nothing. Your code, cases, files and settings last until you close or reload the page, and your browser asks before it lets your work go.
        If something on the page breaks, you get a screen that still lets you download the problem. If the whole tab crashes, nothing asks, so use <a href="#problem-files">Download problem</a> for work you want to keep.
      </p>
      <p>Each tab is separate, so two tabs can hold two problems.</p>
      <p>Only the site’s own files stay behind: your browser caches them, so that you don’t download the 47 MB compiler on every visit.</p>

      <Topic id="sent" title="What leaves your computer" />
      <Table head={['What you do', 'What is sent']}>
        <Row name="Run cases or a stress test">Nothing</Row>
        <Row name="Type code, with or without clangd">Nothing</Row>
        <Row name="Import a problem">Nothing. The bookmark puts it after the <code>#</code> of an address, which browsers keep to themselves. Your history may list that address.</Row>
        <Row name={<><code>g++</code> in the terminal</>}>The file you compile, the files it includes and the flags, to {EXPLORER_HOST}</Row>
        <Row name={<><code>./main</code> in the terminal</>}>The same, and the program’s input, to {EXPLORER_HOST}</Row>
      </Table>
      <p>
        Compiler Explorer is a separate service with a privacy policy of its own, so keep code that must stay private out of the terminal.
        {' '}<a href={`${REPOSITORY}/blob/main/SECURITY.md`}>The security notes</a> have the details.
      </p>
    </>
  );
}
