import { fileRoom, fileText, isCpp, isFileName, type Files } from '../core/files';
import { openShell } from '../engine/shell';
import { send } from './explorer';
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

export function startShell(host: ShellHost) {
  const questions = new Map<number, () => void>();

  const ask = (question: number, compiler: string, body: string) => {
    const { reply, cancel } = send(compiler, body);
    questions.set(question, cancel);
    void reply.then((said) => {
      questions.delete(question);
      if (said) shell.answer(question, said.status, said.text);
    });
  };

  const shell = openShell({
    write: host.write,
    clearScreen: host.clearScreen,
    columns: host.cols,
    source: host.source,
    file: (name) => fileText(host.files(), name),
    fileNames: () => Object.keys(host.files()),
    allowsName: isFileName,
    isCode: isCpp,
    roomFor: (name) => fileRoom(host.files(), name),
    setFile: host.setFile,
    removeFile: (name) => host.setFile(name, null),
    openFile: host.openFile,
    compileCommand: host.compileCommand,
    ask,
    cancel: (question) => questions.get(question)?.(),
  }, MOD_KEY);

  return shell;
}
