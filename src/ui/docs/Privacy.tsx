import { EXPLORER_HOST } from '../../core/explorer';
import { Row, Table, Topic } from './parts';
import { REPOSITORY } from './repository';

export function Privacy() {
  return (
    <>
      <p>
        Your code, cases, files and settings are saved in this browser as you type. There is no account, so they don’t follow you to another
        browser or computer. Clearing the site’s data deletes them.
      </p>
      <p>
        Only one tab saves at a time. A second one says <b>Not saved: open in another tab</b>. There, <b>Use this tab</b> loads what the first one saved, and saves from then on.
      </p>

      <Topic id="sent" title="What leaves your computer" />
      <Table head={['What you do', 'What is sent']}>
        <Row name="Run cases or a stress test">Nothing</Row>
        <Row name="Type code, with or without clangd">Nothing</Row>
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
