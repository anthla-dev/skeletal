import { languages } from 'monaco-editor';
import { CPP } from './editor-theme.js';
import { keep } from './life.js';

const SOURCE = '/main.cpp';

let ask = null;

export function answerQuestions(answer) {
  ask = answer;
  keep(answer, () => { ask = null; });
}

async function answerAbout(about, model, { lineNumber, column }, trigger = null) {
  const answer = model.uri.path === SOURCE ? await ask?.(about, trigger, lineNumber, column) : null;
  return answer ? JSON.parse(answer) : null;
}

languages.registerCompletionItemProvider(CPP, {
  triggerCharacters: ['.', '>', ':'],
  async provideCompletionItems(model, position, { triggerKind, triggerCharacter }) {
    const isTriggered = triggerKind === languages.CompletionTriggerKind.TriggerCharacter;
    const found = await answerAbout('completion', model, position, isTriggered ? triggerCharacter : null);
    return found && {
      incomplete: found.incomplete,
      suggestions: found.suggestions.map(({ kind, isSnippet, ...suggestion }) => ({
        ...suggestion,
        kind: languages.CompletionItemKind[kind],
        insertTextRules: isSnippet ? languages.CompletionItemInsertTextRule.InsertAsSnippet : undefined,
      })),
    };
  },
});

languages.registerHoverProvider(CPP, {
  provideHover: (model, position) => answerAbout('hover', model, position),
});

languages.registerSignatureHelpProvider(CPP, {
  signatureHelpTriggerCharacters: ['(', ','],
  signatureHelpRetriggerCharacters: [')'],
  async provideSignatureHelp(model, position) {
    const value = await answerAbout('signature', model, position);
    return value && { value, dispose() {} };
  },
});

languages.registerDefinitionProvider(CPP, {
  async provideDefinition(model, position) {
    const found = await answerAbout('definition', model, position);
    return found?.map((range) => ({ uri: model.uri, range }));
  },
});
