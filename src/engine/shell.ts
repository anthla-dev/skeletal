import { engine, put, textAt } from './door';

interface TerminalHost {
  write: (text: string) => void;
  clearScreen: () => void;
  columns: () => number;
  source: () => string;
  file: (name: string) => string | undefined;
  fileNames: () => string[];
  allowsName: (name: string) => boolean;
  isCode: (name: string) => boolean;
  roomFor: (name: string) => number;
  setFile: (name: string, text: string) => void;
  removeFile: (name: string) => void;
  openFile: (name: string) => void;
  compileCommand: () => string;
  ask: (question: number, compiler: string, body: string) => void;
  cancel: (question: number) => void;
}

const hosts: TerminalHost[] = [];

export function openShell(host: TerminalHost, modifierKey: string) {
  const id = hosts.push(host) - 1;
  put(modifierKey);
  engine().openShell(id);
  return {
    receive: (data: string) => {
      put(data);
      engine().shellReceive(id);
    },
    typeCompileCommand: () => engine().shellTypeCompileCommand(id),
    typeTestCommand: () => engine().shellTypeTestCommand(id),
    clear: () => engine().shellClear(id),
    stop: () => engine().shellStop(id),
    newProblem: () => engine().shellNewProblem(id),
    answer: (question: number, status: number, text: string) => {
      put(text);
      engine().shellAnswer(id, question, status);
    },
  };
}

function ask<T>(id: number, otherwise: T, question: (host: TerminalHost) => T): T {
  try {
    return question(hosts[id]!);
  } catch (error) {
    reportError(error);
    return otherwise;
  }
}

const tell = (id: number, act: (host: TerminalHost) => void) => ask<void>(id, undefined, act);

export const terminalHosts = {
  terminalWrite: (id: number, at: number, length: number) => tell(id, (host) => host.write(textAt(at, length))),
  terminalClear: (id: number) => tell(id, (host) => host.clearScreen()),
  terminalColumns: (id: number) => ask(id, 0, (host) => host.columns()),
  terminalSource: (id: number) => put(ask(id, '', (host) => host.source())),
  terminalFile: (id: number, at: number, length: number) => {
    const text = ask(id, undefined, (host) => host.file(textAt(at, length)));
    if (text !== undefined) put(text);
    return text !== undefined;
  },
  terminalFileNames: (id: number) => put(ask(id, [], (host) => host.fileNames())),
  terminalAllowsName: (id: number, at: number, length: number) => ask(id, false, (host) => host.allowsName(textAt(at, length))),
  terminalIsCode: (id: number, at: number, length: number) => ask(id, false, (host) => host.isCode(textAt(at, length))),
  terminalRoom: (id: number, at: number, length: number) => ask(id, 0, (host) => host.roomFor(textAt(at, length))),
  terminalSetFile: (id: number, nameAt: number, nameLength: number, at: number, length: number) =>
    tell(id, (host) => host.setFile(textAt(nameAt, nameLength), textAt(at, length))),
  terminalRemoveFile: (id: number, at: number, length: number) => tell(id, (host) => host.removeFile(textAt(at, length))),
  terminalOpenFile: (id: number, at: number, length: number) => tell(id, (host) => host.openFile(textAt(at, length))),
  terminalCompileCommand: (id: number) => put(ask(id, '', (host) => host.compileCommand())),
  terminalAsk: (id: number, question: number, compilerAt: number, compilerLength: number, at: number, length: number) =>
    tell(id, (host) => host.ask(question, textAt(compilerAt, compilerLength), textAt(at, length))),
  terminalCancel: (id: number, question: number) => tell(id, (host) => host.cancel(question)),
};
