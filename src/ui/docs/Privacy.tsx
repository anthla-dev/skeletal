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

      <Topic id="offline" title="What stays in your browser" />
      <p>
        Only the site’s own files, never anything of yours. They take about 140 MB, and clangd adds 80 MB. That way you don’t download the 34 MB compiler on every visit, and Skeletal opens without a connection.
        To remove them, delete the data for this site in your browser’s settings.
      </p>
      <p>
        Without a connection, everything works that you have used once before, except <code>g++</code> in the terminal and <b>Check with GCC</b>, which need {EXPLORER_HOST}. So run something once before a flight, in the C++ version you’ll use.
      </p>

      <Topic id="sent" title="What leaves your computer" />
      <Table head={['What you do', 'What is sent']}>
        <Row name="Run cases or a stress test">Nothing</Row>
        <Row name="Type code, with or without clangd">Nothing</Row>
        <Row name="Import a problem">Nothing. The bookmark puts it after the <code>#</code> of an address, which browsers keep to themselves. Your history may list that address.</Row>
        <Row name="Check with GCC">main.cpp, the files it includes and the input of that case, to {EXPLORER_HOST}</Row>
        <Row name={<><code>g++</code> in the terminal</>}>The file you compile, the files it includes and the flags, to {EXPLORER_HOST}</Row>
        <Row name={<><code>./main</code> in the terminal</>}>The same, and the program’s input, to {EXPLORER_HOST}</Row>
      </Table>
      <p>
        Compiler Explorer is a separate service with a privacy policy of its own, so use neither the terminal nor <b>Check with GCC</b> for code that must stay private.
        {' '}<a href={`${REPOSITORY}/blob/main/SECURITY.md`}>The security notes</a> have the details.
      </p>
    </>
  );
}
