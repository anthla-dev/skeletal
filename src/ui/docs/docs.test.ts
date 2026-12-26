import { createElement } from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import { beforeAll, describe, expect, it, vi } from 'vitest';
import { CORPUS } from '../../../bench/corpus';
import { LIMITS } from '../../core/limits';
import { compileCommand, defaultPrefs } from '../../core/prefs';
import { CHECKERS } from '../../core/problem';
import { VERDICT_LABELS } from '../../core/verdicts';
import { judgeAnswer } from '../../engine/judge';
import { PAUSE_MS } from '../../services/live-check';
import { DocsPage } from './DocsPage';
import { REPOSITORY } from './repository';
import { TIMINGS, ratio } from './timings';
import { WRONG_ANSWER } from './Verdicts';

const REPOSITORY_FILES = Object.keys(import.meta.glob(['/*.md', '/docs/*.md', '/bench/programs/*']));

let html = '';

const every = (pattern: RegExp) => [...html.matchAll(pattern)].map((match) => match[1] ?? '');

const flagsOf = (command: string) => command.split(' ')
  .filter((word) => word.startsWith('-') && word !== '-o')
  .flatMap((flag) => {
    const [option, checks] = flag.split('=');
    return option === '-fsanitize' && checks ? checks.split(',').map((name) => `${option}=${name}`) : [flag];
  });

describe('the documentation page', () => {
  beforeAll(() => {
    vi.stubGlobal('window', new EventTarget());
    html = renderToStaticMarkup(createElement(DocsPage));
    return () => vi.unstubAllGlobals();
  });

  it('has no link that leads nowhere', () => {
    const ids = every(/\sid="([^"]+)"/g);
    const links = every(/\shref="([^"]+)"/g);
    expect(ids.filter((id, i) => ids.indexOf(id) !== i)).toEqual([]);
    expect(links.filter((link) => link.startsWith('#') && !ids.includes(link.slice(1)))).toEqual([]);
    const paths = links.flatMap((link) => link.split(new RegExp(`^${REPOSITORY}/(?:blob|tree)/main`))[1] ?? []);
    expect(paths).toContain('/SECURITY.md');
    expect(paths.filter((path) => !REPOSITORY_FILES.some((file) => `${file}/`.startsWith(`${path}/`)))).toEqual([]);
  });

  it('names every verdict and every way to compare output', () => {
    const labels = [...Object.values(VERDICT_LABELS), ...CHECKERS.map(({ label }) => label)];
    expect(labels.filter((label) => !html.includes(label))).toEqual([]);
  });

  it('explains every flag of the default g++ command', () => {
    const explained = every(/<th scope="row">(.*?)<\/th>/g).join(' ');
    const flags = flagsOf(compileCommand(defaultPrefs(14)));
    expect(flags).toContain('-fsanitize=undefined');
    expect(flags.filter((flag) => !explained.includes(flag))).toEqual([]);
  });

  it('charts every program in the benchmark, each within the time allowance', () => {
    expect(TIMINGS.map(({ program }) => program).sort()).toEqual(CORPUS.map(({ name }) => name).sort());
    expect(TIMINGS.filter((timing) => ratio(timing) > LIMITS.timeAllowance)).toEqual([]);
  });

  it('shows a wrong answer just as Skeletal would', () => {
    const { expected, printed, checkMessage, diff } = WRONG_ANSWER;
    const answer = JSON.stringify({ code: 0, didExecute: true, stdout: printed.trimEnd().split('\n').map((text) => ({ text })) });
    const opinion = judgeAnswer({ timeLimitMs: 2000, checker: 'tokens', eps: 0, expected }, 200, answer, null);
    expect(opinion).toMatchObject({ outcome: { verdict: 'WA', checkMessage, diff } });
  });

  it('says how long the editor waits before it checks the code', () => {
    expect(html).toContain('half a second after you stop typing');
    expect(PAUSE_MS).toBe(500);
  });
});
