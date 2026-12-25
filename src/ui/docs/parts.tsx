import { Fragment, useState, type ReactNode } from 'react';
import { cppTokens } from './cpp-tokens';

const COPIED_MS = 1500;

export function Topic({ id, title }: { id: string; title: string }) {
  return <h3 id={id} className="docs-topic"><a href={`#${id}`}>{title}</a></h3>;
}

export function Keys({ children }: { children: string }) {
  return <span className="docs-keys">{children.split(' + ').map((key) => <kbd key={key}>{key}</kbd>)}</span>;
}

export function Table({ head, children }: { head: string[]; children: ReactNode }) {
  return (
    <div className="docs-table">
      <table>
        <thead>
          <tr>{head.map((title) => <th key={title} scope="col">{title}</th>)}</tr>
        </thead>
        <tbody>{children}</tbody>
      </table>
    </div>
  );
}

export function Row({ name, children }: { name: ReactNode; children: ReactNode }) {
  return (
    <tr>
      <th scope="row">{name}</th>
      <td>{children}</td>
    </tr>
  );
}

export function Note({ title, children }: { title: string; children: ReactNode }) {
  return (
    <div>
      <dt>{title}</dt>
      <dd>{children}</dd>
    </div>
  );
}

function CopyButton({ text }: { text: string }) {
  const [copied, setCopied] = useState(false);
  const copy = async () => {
    await navigator.clipboard.writeText(text);
    setCopied(true);
    setTimeout(() => setCopied(false), COPIED_MS);
  };
  return <button type="button" className="docs-copy" onClick={() => void copy()}>{copied ? 'Copied' : 'Copy'}</button>;
}

export function Cpp({ name = 'C++', code }: { name?: string; code: string }) {
  return (
    <figure className="docs-code">
      <figcaption>{name}<CopyButton text={code} /></figcaption>
      <pre tabIndex={0}><code>{cppTokens(code).map(({ text, kind }, i) => (kind ? <span key={i} className={`cpp-${kind}`}>{text}</span> : text))}</code></pre>
    </figure>
  );
}

export function Command({ code }: { code: string }) {
  return (
    <figure className="docs-code">
      <figcaption>Terminal<CopyButton text={code} /></figcaption>
      <pre className="wrap"><code>{code.split(' ').map((word, i) => <Fragment key={i}><span className="word">{word}</span> </Fragment>)}</code></pre>
    </figure>
  );
}
