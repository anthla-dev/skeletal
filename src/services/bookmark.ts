import { IMPORT_HASH } from '../engine/contract';

interface PageContents {
  text: string;
  samples: [string, string][];
}

function readPage(link: string) {
  const statements = [...document.querySelectorAll<HTMLElement>('.problem-statement')];
  const statement = statements.find((s) => s.getBoundingClientRect().bottom > innerHeight / 2) ?? statements.at(-1);
  if (!statement) {
    alert('Open a problem on Codeforces, and then click this bookmark.');
    return;
  }
  const texts = (kind: string) => [...statement.querySelectorAll<HTMLElement>(`.sample-test .${kind} pre`)].map((pre) => {
    const lines = [...pre.querySelectorAll('.test-example-line')];
    return lines.length ? lines.map((line) => line.textContent ?? '').join('\n') : pre.innerText;
  });
  const outputs = texts('output');
  const page: PageContents = {
    text: statement.innerText,
    samples: texts('input').map((input, i) => [input, outputs[i] ?? '']),
  };
  open(link + encodeURIComponent(JSON.stringify(page)), '_blank', 'noopener');
}

export const bookmarkAddress = () => `javascript:${encodeURIComponent(`(${readPage})(${JSON.stringify(`${location.origin}/${IMPORT_HASH}`)})`)}`;
