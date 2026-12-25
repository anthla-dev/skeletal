import { dim, red } from '../core/ansi';
import { parse, type Command } from '../core/command';
import { CODEFORCES_GCC, EXPLORER_HOST, GCC, GCC_COMMANDS, OUTPUT_CUT, compileRequest, runRequest, signalMessage, type Answer, type Build, type Gcc } from '../core/explorer';
import { FIRST_INPUT, SOURCE, fileRoom, fileText, hasFile, isFileName, withoutDotSlash, type Files } from '../core/files';
import { formatBytes } from '../core/format';
import { planCompile } from '../core/gpp';
import { includedFiles } from '../core/includes';
import { printable, splitKeys } from '../core/keys';
import { LIMITS, MB } from '../core/limits';
import { CANCELLED, send } from './explorer';
import { LineEditor } from './line-editor';
import { MOD_KEY } from './platform';

export interface ShellHost {
  write: (text: string) => void;
  cols: () => number;
  clearScreen: () => void;
  source: () => string;
  files: () => Files;
  setFile: (name: string, text: string | null) => void;
  openFile: (name: string) => void;
  compileCommand: () => string;
}

interface Sink {
  write: (text: string) => void;
  close: () => void;
  terminal: boolean;
}

interface Input {
  line: string;
  onLine: (text: string) => void;
  onEof: () => void;
  onInterrupt: () => void;
}

const BUILTINS = ['cat', 'cd', 'clear', 'code', 'echo', 'help', 'ls', 'rm', 'time'];

const help = (compileCommand: string) => [
  `Compile the editor's code (it is ${SOURCE}) with your usual flags. ${MOD_KEY}+Shift+B types this for you, and Settings changes it:`,
  `  ${compileCommand}`,
  `g++ is GCC ${GCC.version} on Compiler Explorer (${EXPLORER_HOST}): your code and its input are sent there to compile and run.`,
  `Codeforces has other versions: g++-13 is its ${CODEFORCES_GCC['c++20'].version} for C++20, and g++-14 its ${CODEFORCES_GCC['c++23'].version} for C++23.`,
  'Run it, type the input, then press Ctrl+D to send it; Ctrl+C stops waiting:',
  '  ./main',
  `Keep a test in a file: click + beside ${SOURCE} (or type code in1), paste the input there, then run on it:`,
  '  ./main < in1        ./main < in1 > out1',
  'Other .cpp files compile the same way, such as a brute force: g++ brute.cpp -o brute',
  'Also: ls, cat FILE, code FILE (opens it in the editor), echo TEXT > FILE, rm FILE, time ./main < in1, clear.',
  'Join commands with && or ;. Ctrl+V pastes, Ctrl+C copies what you select.',
  '',
].join('\n');

export class Shell {
  private programs = new Map<string, Build>();
  private mode: 'prompt' | 'input' | 'busy' = 'busy';
  private pending = '';
  private echo = '';
  private input: Input | null = null;
  private interrupt: (() => void) | null = null;
  private atLineStart = true;
  private lastRun: { ms: number | null } | null = null;
  private problem = 0;

  private editor = new LineEditor({
    write: (text) => {
      this.host.write(text);
      this.atLineStart = false;
    },
    cols: () => this.host.cols(),
    candidates: (word, first) => this.candidates(word, first),
    submit: (line) => {
      this.out('\n');
      this.mode = 'busy';
      void this.execute(line);
    },
    interrupt: () => {
      this.out('^C\n');
      this.prompt();
    },
    clear: () => this.clear(),
  });

  constructor(private host: ShellHost) {}

  start() {
    this.prompt();
  }

  newProblem() {
    this.problem++;
    this.programs.clear();
    this.stop();
  }

  stop() {
    this.pending = '';
    if (this.input) {
      this.input.line = '';
      this.input.onInterrupt();
    } else this.interrupt?.();
  }

  clear() {
    this.host.clearScreen();
    this.atLineStart = true;
    if (this.mode === 'prompt') this.editor.redraw();
  }

  typeCompileCommand() {
    this.type(this.host.compileCommand());
  }

  typeTestCommand() {
    const compile = this.host.compileCommand();
    const test = `./${this.usualProgram(compile)} < ${FIRST_INPUT}`;
    const both = compile.endsWith(test) ? compile : `${compile} && ${test}`;
    const waiting = this.mode === 'prompt' ? this.editor.text : this.pending.split('\x15').at(-1);
    this.type(waiting === compile || waiting === both ? both : test);
  }

  receive(data: string) {
    if (this.mode === 'busy') {
      if (data.includes('\x03')) {
        this.pending = '';
        this.interrupt?.();
      } else this.pending += data;
      return;
    }
    const keys = splitKeys(data);
    for (const [k, key] of keys.entries()) {
      if (this.isBusy()) {
        this.pending += keys.slice(k).join('');
        break;
      }
      if (this.mode === 'prompt') this.editor.key(key);
      else this.inputKey(key);
    }
    this.flushEcho();
    if (this.mode === 'prompt') this.editor.settle();
  }

  private type(command: string) {
    if (this.mode === 'input') this.stop();
    this.receive(`\x05\x15${command}`);
  }

  private usualProgram(compile: string): string {
    const steps = parse(compile);
    for (const { command: { argv: [name = '', ...args] } } of 'error' in steps ? [] : steps) {
      const plan = Object.hasOwn(GCC_COMMANDS, name) ? planCompile(name, args, Object.keys(this.host.files())) : null;
      if (plan && !('error' in plan) && plan.source === SOURCE) return plan.output;
    }
    return 'main';
  }

  private isBusy() {
    return this.mode === 'busy';
  }

  private out(text: string) {
    if (!text) return;
    this.host.write(text);
    this.atLineStart = text.endsWith('\n') || text.endsWith('\n\x1b[0m');
  }

  private flushEcho() {
    if (this.echo) {
      this.out(this.echo);
      this.echo = '';
    }
  }

  private fail(message: string, status = 1) {
    this.out(`${message}\n`);
    return status;
  }

  private prompt() {
    if (!this.atLineStart) this.out('\n');
    this.mode = 'prompt';
    this.editor.open();
    if (this.pending) {
      const p = this.pending;
      this.pending = '';
      this.receive(p);
    }
  }

  private names() {
    return [SOURCE, ...Object.keys(this.host.files()), ...this.programs.keys()];
  }

  private candidates(word: string, first: boolean) {
    if (word.startsWith('./')) return [...this.programs.keys()];
    return first ? [...Object.keys(GCC_COMMANDS), ...BUILTINS, ...this.programs.keys()] : this.names();
  }

  private inputKey(k: string) {
    const input = this.input!;
    if (printable(k)) {
      input.line += k;
      this.echo += k;
      return;
    }
    switch (k) {
      case '\r':
      case '\n': {
        const text = `${input.line}\n`;
        input.line = '';
        this.echo += '\n';
        this.flushEcho();
        input.onLine(text);
        return;
      }
      case '\x7f':
      case '\b':
        if (input.line) {
          input.line = input.line.slice(0, -1);
          this.echo += '\b \b';
        }
        return;
      case '\x15':
        this.echo += '\b \b'.repeat(input.line.length);
        input.line = '';
        return;
      case '\x04':
        this.flushEcho();
        if (input.line) {
          const text = input.line;
          input.line = '';
          this.echo += '\n';
          this.flushEcho();
          input.onLine(`${text}\n`);
        }
        input.onEof();
        return;
      case '\x03':
        this.flushEcho();
        input.onInterrupt();
        return;
    }
  }

  private enterInput(handlers: Omit<Input, 'line'>) {
    this.input = { line: '', ...handlers };
    this.mode = 'input';
    if (this.pending) {
      const p = this.pending;
      this.pending = '';
      this.receive(p);
    }
  }

  private leaveInput() {
    if (this.input?.line) this.pending = this.input.line + this.pending;
    this.input = null;
    if (this.mode === 'input') this.mode = 'busy';
  }

  private async execute(line: string) {
    this.editor.remember(line);
    const steps = parse(line);
    if ('error' in steps) {
      this.fail(`skeletal: ${steps.error}`);
      this.prompt();
      return;
    }
    let status = 0;
    for (const [i, step] of steps.entries()) {
      if (steps[i - 1]?.operator === '&&' && status !== 0) continue;
      try {
        status = await this.run(step.command);
      } catch (e) {
        status = this.fail(`skeletal: ${e instanceof Error ? e.message : String(e)}`);
      }
      if (status === 130) break;
    }
    this.interrupt = null;
    this.prompt();
  }

  private readFile(name: string): string | null {
    if (name === SOURCE || name === `./${SOURCE}`) return this.host.source();
    return fileText(this.host.files(), withoutDotSlash(name)) ?? null;
  }

  private terminalSink(): Sink {
    let shown = 0;
    let cut = false;
    return {
      terminal: true,
      write: (text) => {
        if (cut) return;
        if (shown + text.length > LIMITS.terminalChars) {
          this.out(text.slice(0, LIMITS.terminalChars - shown));
          this.out(`\n${dim(`[output cut off after ${formatBytes(LIMITS.terminalChars)} in the terminal; use > FILE to keep all of it]`)}\n`);
          cut = true;
          return;
        }
        shown += text.length;
        this.out(text);
      },
      close: () => {},
    };
  }

  private fileSink(target: { file: string; append: boolean }): Sink | string {
    const name = withoutDotSlash(target.file);
    if (name === SOURCE) return `skeletal: ${SOURCE} is the editor's code and can't be written here`;
    if (!isFileName(name)) return `skeletal: ${target.file}: can't create a file with that name`;
    const files = this.host.files();
    if (!hasFile(files, name) && Object.keys(files).length >= LIMITS.maxFiles) return `skeletal: ${name}: too many files (at most ${LIMITS.maxFiles}); rm some first`;
    let text = target.append ? fileText(files, name) ?? '' : '';
    const room = fileRoom(files, name);
    if (text.length > room) text = text.slice(0, room);
    let cut = false;
    const problem = this.problem;
    this.programs.delete(name);
    this.host.setFile(name, text);
    return {
      terminal: false,
      write: (t) => {
        if (cut || problem !== this.problem) return;
        if (text.length + t.length > room) {
          text += t.slice(0, room - text.length);
          cut = true;
        } else text += t;
      },
      close: () => {
        if (problem !== this.problem) return;
        this.host.setFile(name, text);
        if (cut) {
          const why = room < LIMITS.fileChars ? `files can hold ${formatBytes(LIMITS.totalFileChars)} in all` : `a file can hold ${formatBytes(LIMITS.fileChars)}`;
          this.out(`${dim(`[${name} was cut off at ${(room / MB).toFixed(1)} MB: ${why}]`)}\n`);
        }
      },
    };
  }

  private async run(cmd: Command): Promise<number> {
    let stdin: string | null = null;
    if (cmd.stdin !== null) {
      stdin = this.readFile(cmd.stdin);
      if (stdin === null) return this.fail(`skeletal: ${cmd.stdin}: No such file or directory`);
    }
    const sink = cmd.stdout ? this.fileSink(cmd.stdout) : this.terminalSink();
    if (typeof sink === 'string') return this.fail(sink);
    try {
      return await this.dispatch(cmd.argv[0] ?? '', cmd.argv.slice(1), stdin, sink);
    } finally {
      sink.close();
    }
  }

  private async dispatch(name: string, args: string[], stdin: string | null, sink: Sink): Promise<number> {
    switch (name) {
      case 'help':
        sink.write(help(this.host.compileCommand()));
        return 0;
      case 'clear':
        this.clear();
        return 0;
      case 'cd':
        return 0;
      case 'echo': {
        const noNewline = args[0] === '-n';
        sink.write(`${(noNewline ? args.slice(1) : args).join(' ')}${noNewline ? '' : '\n'}`);
        return 0;
      }
      case 'ls': {
        const programs = new Set(this.programs.keys());
        const names = [...new Set(this.names())].sort();
        sink.write(`${names.map((n) => (programs.has(n) && sink.terminal ? `\x1b[1;32m${n}\x1b[0m` : n)).join(sink.terminal ? '  ' : '\n')}\n`);
        return 0;
      }
      case 'cat': {
        if (!args.length) {
          if (stdin !== null) {
            sink.write(stdin);
            return 0;
          }
          return this.readTyped((text) => sink.write(text));
        }
        let status = 0;
        for (const a of args) {
          const text = this.readFile(a);
          if (text === null) status = this.fail(`cat: ${a}: No such file or directory`);
          else sink.write(text);
        }
        return status;
      }
      case 'rm': {
        const force = args.some((a) => /^-\w*f/.test(a));
        let status = 0;
        for (const a of args.filter((x) => !x.startsWith('-'))) {
          const n = withoutDotSlash(a);
          if (n === SOURCE) status = this.fail(`rm: ${SOURCE} is the editor's code and can't be removed`);
          else if (this.programs.delete(n)) continue;
          else if (hasFile(this.host.files(), n)) this.host.setFile(n, null);
          else if (!force) status = this.fail(`rm: cannot remove '${a}': No such file or directory`);
        }
        return status;
      }
      case 'code': {
        if (!args.length) return this.fail('code: name a file to open, like code in1');
        let status = 0;
        for (const a of args) {
          const file = withoutDotSlash(a);
          if (file === SOURCE) {
            this.host.openFile(file);
            continue;
          }
          if (!isFileName(file)) {
            status = this.fail(`code: ${a}: can't create a file with that name`);
            continue;
          }
          if (this.programs.has(file)) {
            status = this.fail(`code: ${a} is a compiled program, not a text file`);
            continue;
          }
          const files = this.host.files();
          if (!hasFile(files, file)) {
            if (Object.keys(files).length >= LIMITS.maxFiles) {
              status = this.fail(`code: ${file}: too many files (at most ${LIMITS.maxFiles}); rm some first`);
              continue;
            }
            this.host.setFile(file, '');
          }
          this.host.openFile(file);
        }
        return status;
      }
      case 'time': {
        const [program, ...programArgs] = args;
        if (program === undefined) return 0;
        this.lastRun = null;
        const t0 = performance.now();
        const status = await this.dispatch(program, programArgs, stdin, sink);
        if (status === 130) return status;
        const run = this.lastRun as { ms: number | null } | null;
        const ms = run?.ms ?? Math.round(performance.now() - t0);
        if (!this.atLineStart) this.out('\n');
        this.out(`${dim(`real ${ms < 1000 ? `${ms} ms` : `${(ms / 1000).toFixed(2)} s`}`)}\n`);
        return status;
      }
    }
    const gcc = Object.hasOwn(GCC_COMMANDS, name) ? GCC_COMMANDS[name] : undefined;
    if (gcc) return this.compile(gcc, name, args);
    const program = this.findProgram(name);
    if (program) return this.exec(program, stdin, sink);
    const plain = withoutDotSlash(name);
    if (plain === SOURCE || hasFile(this.host.files(), plain)) return this.fail(`skeletal: ${name}: Permission denied`, 126);
    const compiled = [...this.programs.keys()];
    const list = compiled.length ? ` (your compiled program${compiled.length > 1 ? 's are' : ' is'} ${compiled.map((n) => `./${n}`).join(', ')})` : '';
    if (name.startsWith('./')) return this.fail(`skeletal: ${name}: No such file or directory${list || ' (compile it first, with g++)'}`, 127);
    return this.fail(`${name}: command not found${list || (this.editor.remembered < 3 ? ' (type help to see the commands)' : '')}`, 127);
  }

  private findProgram(name: string): Build | null {
    const plain = withoutDotSlash(name);
    return this.programs.get(plain) ?? this.programs.get(`${plain}.exe`) ?? this.programs.get(plain.replace(/\.exe$/, '')) ?? null;
  }

  private readTyped(onText: (text: string) => void): Promise<number> {
    return new Promise((resolve) => {
      this.enterInput({
        onLine: onText,
        onEof: () => {
          this.leaveInput();
          resolve(0);
        },
        onInterrupt: () => {
          this.out('^C\n');
          this.leaveInput();
          resolve(130);
        },
      });
    });
  }

  private async ask(status: string, build: Build, body: object): Promise<Answer | number> {
    this.host.write(dim(status));
    const problem = this.problem;
    const job = send(build, body);
    this.interrupt = job.cancel;
    const res = await job.result;
    this.interrupt = null;
    this.host.write('\r\x1b[K');
    this.atLineStart = true;
    if (problem !== this.problem || ('error' in res && res.error === CANCELLED)) return this.fail('^C', 130);
    if ('error' in res) return this.fail(red(`skeletal: ${res.error}`));
    return res;
  }

  private async compile(gcc: Gcc, name: string, args: string[]): Promise<number> {
    const files = this.host.files();
    const plan = planCompile(name, args, Object.keys(files));
    if ('error' in plan) return this.fail(plan.error);
    const source = this.readFile(plan.source) ?? '';
    const build: Build = { gcc, name: plan.source, source, args: plan.args, files: includedFiles(source, { ...files, [SOURCE]: this.host.source() }) };
    const answer = await this.ask(`compiling ${plan.source} on ${EXPLORER_HOST}…`, build, compileRequest(build));
    if (typeof answer === 'number') return answer;
    this.out(answer.stdout + answer.stderr);
    if (answer.code !== 0) return 1;
    if (hasFile(this.host.files(), plan.output)) this.host.setFile(plan.output, null);
    this.programs.set(plan.output, build);
    return 0;
  }

  private async exec(program: Build, stdin: string | null, sink: Sink): Promise<number> {
    if (stdin === null) {
      this.out(`${dim('type the input, then press Ctrl+D to run')}\n`);
      let typed = '';
      if ((await this.readTyped((t) => { typed += t; })) === 130) return 130;
      stdin = typed;
    }
    const answer = await this.ask(`running on ${EXPLORER_HOST}…`, program, runRequest(program, stdin));
    if (typeof answer === 'number') return answer;
    if (!answer.ran) {
      this.out((answer.build ? answer.build.stdout + answer.build.stderr : '') + answer.stderr);
      return 1;
    }
    sink.write(answer.stdout);
    this.out(answer.stderr);
    this.lastRun = { ms: answer.ms };
    if (!this.atLineStart && (answer.code !== 0 || answer.truncated)) this.out('\n');
    if (answer.truncated) return this.fail(dim(`[${OUTPUT_CUT}]`));
    if (answer.timedOut) return 124;
    const signal = signalMessage(answer.code);
    if (signal) return this.fail(red(signal), answer.code);
    if (answer.code !== 0) this.out(`${dim(`exit code ${answer.code}`)}\n`);
    return answer.code;
  }
}
