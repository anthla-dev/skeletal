import type { MouseEvent, ReactNode } from 'react';
import { LIMITS } from '../../core/limits';
import { MOD_KEY } from '../../services/platform';
import { useActiveSection } from '../hooks/useActiveSection';
import { useHashTarget } from '../hooks/useHashTarget';
import { Checkers } from './Checkers';
import { Codeforces } from './Codeforces';
import { Editing } from './Editing';
import { Importing } from './Importing';
import { Interactive } from './Interactive';
import { Limits } from './Limits';
import { Privacy } from './Privacy';
import { Questions } from './Questions';
import { REPOSITORY } from './repository';
import { Speed } from './Speed';
import { Start } from './Start';
import { Stress } from './Stress';
import { Terminal } from './Terminal';
import { Verdicts } from './Verdicts';

const SECTIONS = [
  { id: 'start', tab: 'Start', title: 'Getting started', Body: Start },
  { id: 'import', tab: 'Import', title: 'Importing a problem', Body: Importing },
  { id: 'verdicts', tab: 'Verdicts', title: 'Verdicts', Body: Verdicts },
  { id: 'speed', tab: 'Speed', title: 'Speed', Body: Speed },
  { id: 'limits', tab: 'Limits', title: 'Limits', Body: Limits },
  { id: 'stress', tab: 'Stress tests', title: 'Stress tests', Body: Stress },
  { id: 'checkers', tab: 'Checkers', title: 'Checkers', Body: Checkers },
  { id: 'interactive', tab: 'Interactive', title: 'Interactive problems', Body: Interactive },
  { id: 'terminal', tab: 'Terminal', title: 'The terminal', Body: Terminal },
  { id: 'editor', tab: 'Editor', title: 'The editor', Body: Editing },
  { id: 'privacy', tab: 'Privacy', title: 'Saving and privacy', Body: Privacy },
  { id: 'codeforces', tab: 'Codeforces', title: 'Differences from Codeforces', Body: Codeforces },
  { id: 'questions', tab: 'Questions', title: 'Common questions', Body: Questions },
];

const IDS = SECTIONS.map(({ id }) => id);
const REACHED_AT = 120;

const FACTS: { title: string; text: ReactNode; href: string; more: string }[] = [
  {
    title: `You get ${LIMITS.timeAllowance} times the time limit`,
    text: 'Your program runs as WebAssembly, which is often slower than native code. A case fails on time only past that, and says Accepted, but slow from the limit on.',
    href: '#speed',
    more: 'How the speed compares',
  },
  {
    title: 'Nothing is saved',
    text: `Your code and cases are gone once you close or reload the page. ${MOD_KEY}+Shift+S keeps them in a file. Only the terminal and Check with GCC send code anywhere.`,
    href: '#privacy',
    more: 'Saving and privacy',
  },
  {
    title: 'Run uses Clang, not GCC',
    text: 'size_t has 32 bits there, for example. The terminal has real g++ for a second opinion.',
    href: '#codeforces',
    more: 'All the differences',
  },
];

function centerInStrip(tab: HTMLAnchorElement | null) {
  const strip = tab?.parentElement;
  if (tab && strip) strip.scrollTo({ left: tab.offsetLeft - (strip.clientWidth - tab.offsetWidth) / 2 });
}

function returnToEditor(event: MouseEvent) {
  const editor = window.opener as Window | null;
  if (editor && !editor.closed) window.close();
  if (window.closed) event.preventDefault();
  else window.name = '';
}

export function DocsPage() {
  const active = useActiveSection(IDS, REACHED_AT);
  useHashTarget();
  return (
    <>
      <header className="docs-top">
        <a className="docs-home" href="/" onClick={returnToEditor}>Skeletal</a>
        <a className="tb-button" href={REPOSITORY}>GitHub</a>
        <a className="docs-open" href="/" onClick={returnToEditor}>Open the editor</a>
      </header>

      <section className="docs-intro" aria-labelledby="docs-title">
        <h1 id="docs-title">Skeletal documentation</h1>
        <p>
          Write C++ beside your test cases, press Run, and get a verdict for each one, as on Codeforces.
          This page explains how verdicts are decided, what each part does, and where Skeletal differs from the real judge.
        </p>
        <ul>
          {FACTS.map(({ title, text, href, more }) => (
            <li key={href}>
              <b>{title}</b>
              <p>{text}</p>
              <a href={href}>{more}</a>
            </li>
          ))}
        </ul>
      </section>

      <nav className="docs-tabs" aria-label="Sections">
        {SECTIONS.map(({ id, tab }) => (
          <a key={id} href={`#${id}`} aria-current={id === active || undefined} ref={id === active ? centerInStrip : undefined}>{tab}</a>
        ))}
      </nav>

      <main>
        {SECTIONS.map(({ id, title, Body }) => (
          <section key={id} id={id} aria-labelledby={`${id}-title`}>
            <h2 id={`${id}-title`}><a href={`#${id}`}>{title}</a></h2>
            <div className="docs-body"><Body /></div>
          </section>
        ))}
      </main>
    </>
  );
}
