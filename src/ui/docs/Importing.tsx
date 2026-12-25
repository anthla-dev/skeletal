import { INTERACTOR } from '../../core/files';
import { CHECKERS, type Checker } from '../../core/problem';
import { MOD_KEY } from '../../services/platform';
import { Keys, Row, Table } from './parts';

const checkerLabel = (id: Checker) => CHECKERS.find((c) => c.id === id)?.label;

export function Importing() {
  return (
    <>
      <p><b>Import</b>, at the top of the page, gives you two ways to bring in a problem from Codeforces, so that you don’t copy each sample by hand.</p>
      <ul>
        <li>
          <b>A bookmark.</b> Drag <b>Import into Skeletal</b> to your bookmarks bar once. From then on, click it while a problem is open on Codeforces, and the problem opens here in a new tab.
          If you don’t see the bar, <Keys>{`${MOD_KEY} + Shift + B`}</Keys> shows it.
        </li>
        <li><b>Copy and paste.</b> On the problem’s page, press <Keys>{`${MOD_KEY} + A`}</Keys> and <Keys>{`${MOD_KEY} + C`}</Keys>. Then open <b>Import</b> and press <Keys>{`${MOD_KEY} + V`}</Keys>.</li>
      </ul>
      <Table head={['What comes along', 'Good to know']}>
        <Row name="The name and both limits">Limits outside <a href="#limits">what Skeletal allows</a> are moved inside, and you are told.</Row>
        <Row name="The samples">Codeforces shows no other tests, so passing them doesn’t mean that your solution is right.</Row>
        <Row name="How to compare the output">
          <b>{checkerLabel('tokens_ci')}</b>, <b>{checkerLabel('float')}</b> or <b>{checkerLabel('interactive')}</b>, if the statement asks for it.
          If several answers are right, add a <a href="#checkers">checker</a> yourself.
        </Row>
        <Row name="A link to the statement, and Submit">Only with the bookmark. The text of a page doesn’t say what its address is.</Row>
      </Table>
      <p>
        Pages in English and Russian both work. An interactive problem also needs your own <a href="#interactive">{INTERACTOR}</a>.
        Pasting replaces the problem you have open, unless you keep its code, and <b>Undo</b> brings it back.
      </p>
    </>
  );
}
