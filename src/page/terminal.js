import { FitAddon } from '@xterm/addon-fit';
import { Terminal } from '@xterm/xterm';
import '@xterm/xterm/css/xterm.css';
import { cssValue } from './css.js';
import { keep } from './life.js';

const ANSI = {
  black: '#000000',
  red: '#CD3131',
  green: '#0DBC79',
  yellow: '#E5E510',
  blue: '#2472C8',
  magenta: '#BC3FBC',
  cyan: '#11A8CD',
  white: '#E5E5E5',
  brightBlack: '#666666',
  brightRed: '#F14C4C',
  brightGreen: '#23D18B',
  brightYellow: '#F5F543',
  brightBlue: '#3B8EEA',
  brightMagenta: '#D670D6',
  brightCyan: '#29B8DB',
  brightWhite: '#E5E5E5',
};

const theme = () => ({
  background: cssValue('--window'),
  foreground: '#CCCCCC',
  cursor: cssValue('--fg'),
  cursorAccent: cssValue('--window'),
  selectionBackground: '#3994BC33',
  scrollbarSliderBackground: cssValue('--scrollbar'),
  scrollbarSliderHoverBackground: cssValue('--scrollbar-hover'),
  scrollbarSliderActiveBackground: cssValue('--scrollbar-active'),
  ...ANSI,
});

function openWebLink(address) {
  const { href, protocol } = new URL(address);
  if (protocol !== 'https:' && protocol !== 'http:') return;
  if (confirm(`Open ${href} in a new tab?\n\nA program printed this link, so check it's one you trust.`)) open(href, '_blank', 'noopener,noreferrer');
}

function isForTheProgram(terminal, event) {
  if (event.ctrlKey && event.code === 'Backquote') return false;
  const isCtrl = event.ctrlKey && !event.altKey && !event.metaKey;
  if (isCtrl && event.code === 'KeyV') return false;
  if (event.shiftKey && !event.ctrlKey && event.code === 'Insert') return false;
  if (isCtrl && !event.shiftKey && (event.code === 'KeyC' || event.code === 'Insert') && terminal.hasSelection()) return false;
  if (isCtrl && event.shiftKey && event.code === 'KeyC') {
    if (event.type === 'keydown') {
      event.preventDefault();
      if (terminal.hasSelection()) navigator.clipboard?.writeText(terminal.getSelection()).catch(() => {});
    }
    return false;
  }
  return true;
}

export function openTerminal(host, fontSize, hear) {
  const terminal = new Terminal({
    fontFamily: cssValue('--mono'),
    fontSize,
    lineHeight: 1,
    cursorBlink: false,
    cursorStyle: 'block',
    cursorInactiveStyle: 'outline',
    minimumContrastRatio: 4.5,
    convertEol: true,
    scrollback: 5000,
    theme: theme(),
    linkHandler: { activate: (_event, address) => openWebLink(address), allowNonHttpProtocols: false },
  });
  const fitting = new FitAddon();
  terminal.loadAddon(fitting);
  terminal.attachCustomKeyEventHandler((event) => isForTheProgram(terminal, event));
  terminal.open(host);
  terminal.onData((keys) => hear(keys));

  const fit = () => {
    if (!host.clientWidth || !host.clientHeight) return;
    const { cols, rows } = fitting.proposeDimensions() ?? {};
    if (cols >= 2 && rows >= 2 && (cols !== terminal.cols || rows !== terminal.rows)) terminal.resize(cols, rows);
  };
  const sizes = new ResizeObserver(fit);
  sizes.observe(host);
  keep(terminal, () => {
    sizes.disconnect();
    terminal.dispose();
  });

  return {
    write: (text) => terminal.write(text),
    clear: () => terminal.write('\x1b[2J\x1b[3J\x1b[H'),
    get columns() { return terminal.cols; },
    fit,
    focus: () => terminal.focus(),
    setFontSize(size) {
      terminal.options.fontSize = size;
      fit();
    },
  };
}
