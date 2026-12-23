import { dim } from '../core/ansi';
import { withoutDotSlash } from '../core/files';
import { formatBytes } from '../core/format';
import { printable } from '../core/keys';
import { KB, LIMITS, MB } from '../core/limits';
import { LOCAL_KEYS, readLocal, writeLocal } from './storage';

interface Terminal {
  write: (text: string) => void;
  cols: () => number;
  candidates: (word: string, first: boolean) => string[];
  submit: (line: string) => void;
  interrupt: () => void;
  clear: () => void;
}

const PROMPT = '\x1b[32m$\x1b[0m ';
const PROMPT_LEN = 2;
const HINT = 'type help to see the commands';
const HISTORY_MAX = 200;
const HISTORY_LINE_MAX = 4096;

function loadHistory(): string[] {
  const h = readLocal(LOCAL_KEYS.history);
  return Array.isArray(h) ? h.filter((x): x is string => typeof x === 'string').slice(-HISTORY_MAX) : [];
}

export class LineEditor {
  private line = '';
  private cursor = 0;
  private drawn = 0;
  private history = loadHistory();
  private histPos = this.history.length;
  private draft = '';
  private dirty = false;
  private tooLong = 0;

  constructor(private terminal: Terminal) {}

  get remembered() {
    return this.history.length;
  }

  open() {
    this.line = '';
    this.cursor = 0;
    this.histPos = this.history.length;
    this.redraw();
  }

  redraw() {
    this.drawn = 0;
    this.render(true);
  }

  key(k: string) {
    const { line, cursor } = this;
    if (printable(k)) {
      if (line.length + k.length > LIMITS.commandChars) {
        this.tooLong = k.length;
        return;
      }
      return this.setLine(line.slice(0, cursor) + k + line.slice(cursor), cursor + k.length);
    }
    switch (k) {
      case '\r':
      case '\n':
        this.leave();
        this.terminal.submit(line);
        return;
      case '\x7f':
      case '\b':
        if (cursor > 0) this.setLine(line.slice(0, cursor - 1) + line.slice(cursor), cursor - 1);
        return;
      case '\x1b[3~':
      case '\x04':
        if (cursor < line.length) this.setLine(line.slice(0, cursor) + line.slice(cursor + 1), cursor);
        return;
      case '\x1b[D': case '\x02':
        if (cursor > 0) this.setLine(line, cursor - 1);
        return;
      case '\x1b[C': case '\x06':
        if (cursor < line.length) this.setLine(line, cursor + 1);
        return;
      case '\x1b[H': case '\x1bOH': case '\x1b[1~': case '\x01':
        return this.setLine(line, 0);
      case '\x1b[F': case '\x1bOF': case '\x1b[4~': case '\x05':
        return this.setLine(line, line.length);
      case '\x1b[1;5D': case '\x1bb': {
        const m = /\S+\s*$/.exec(line.slice(0, cursor));
        return this.setLine(line, m ? m.index : 0);
      }
      case '\x1b[1;5C': case '\x1bf': {
        const m = /^\s*\S+/.exec(line.slice(cursor));
        return this.setLine(line, cursor + (m ? m[0].length : line.length - cursor));
      }
      case '\x15':
        return this.setLine(line.slice(cursor), 0);
      case '\x0b':
        return this.setLine(line.slice(0, cursor), cursor);
      case '\x17': {
        const m = /\S*\s*$/.exec(line.slice(0, cursor))!;
        return this.setLine(line.slice(0, m.index) + line.slice(cursor), m.index);
      }
      case '\x1b[A':
        if (this.histPos > 0) {
          if (this.histPos === this.history.length) this.draft = line;
          this.histPos--;
          this.setLine(this.history[this.histPos] ?? '');
        }
        return;
      case '\x1b[B':
        if (this.histPos < this.history.length) {
          this.histPos++;
          this.setLine(this.history[this.histPos] ?? this.draft);
        }
        return;
      case '\x03':
        this.leave();
        this.terminal.interrupt();
        return;
      case '\x0c':
        this.terminal.clear();
        return;
      case '\t':
        this.complete();
        return;
    }
  }

  settle() {
    if (this.tooLong) {
      const size = this.tooLong < MB ? `${Math.ceil(this.tooLong / KB)} KB` : `${(this.tooLong / MB).toFixed(1)} MB`;
      this.tooLong = 0;
      this.render();
      this.terminal.write(`\n${dim(`[that paste is ${size}, too long for a command (${formatBytes(LIMITS.commandChars)} at most), so it was left out; for a big input, paste it into a file tab, then run ./main < in1]`)}\n`);
      this.render(true);
    } else if (this.dirty) this.render();
  }

  remember(line: string) {
    if (!line.trim() || line.length > HISTORY_LINE_MAX || this.history[this.history.length - 1] === line) return;
    this.history.push(line);
    if (this.history.length > HISTORY_MAX) this.history.splice(0, this.history.length - HISTORY_MAX);
    writeLocal(LOCAL_KEYS.history, this.history);
  }

  private render(fresh = false) {
    this.dirty = false;
    const cols = Math.max(1, this.terminal.cols());
    let s = '';
    const up = fresh ? 0 : Math.floor(this.drawn / cols);
    if (up > 0) s += `\x1b[${up}A`;
    s += `\r\x1b[J${PROMPT}${this.line}`;
    if (!this.line && this.history.length === 0) {
      s += `${dim(HINT)}\r\x1b[${PROMPT_LEN}C`;
      this.drawn = PROMPT_LEN;
    } else {
      const end = PROMPT_LEN + this.line.length;
      if (end % cols === 0) s += '\n';
      const target = PROMPT_LEN + this.cursor;
      const rows = Math.floor(end / cols) - Math.floor(target / cols);
      if (rows > 0) s += `\x1b[${rows}A`;
      s += '\r';
      if (target % cols) s += `\x1b[${target % cols}C`;
      this.drawn = target;
    }
    this.terminal.write(s);
  }

  private setLine(line: string, cursor = line.length) {
    this.line = line;
    this.cursor = cursor;
    this.dirty = true;
  }

  private leave() {
    this.cursor = this.line.length;
    this.render();
  }

  private complete() {
    const before = this.line.slice(0, this.cursor);
    const word = /\S*$/.exec(before)![0];
    const head = before.slice(0, before.length - word.length);
    const first = /(^|&&|;)\s*$/.test(head);
    const prefix = withoutDotSlash(word);
    const matches = [...new Set(this.terminal.candidates(word, first))].filter((c) => c.startsWith(prefix)).sort();
    let [common] = matches;
    if (common === undefined) return;
    for (const m of matches) while (!m.startsWith(common)) common = common.slice(0, -1);
    const add = common.slice(prefix.length) + (matches.length === 1 ? ' ' : '');
    if (add) {
      this.setLine(this.line.slice(0, this.cursor) + add + this.line.slice(this.cursor), this.cursor + add.length);
    } else {
      const saved = this.cursor;
      this.leave();
      this.terminal.write(`\n${matches.join('  ')}\n`);
      this.cursor = saved;
      this.redraw();
    }
  }
}
