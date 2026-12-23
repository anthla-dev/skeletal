import type * as Monaco from 'monaco-editor';
import { SOURCE } from '../../core/files';
import { CLANGD_URI, type LspRange } from '../../core/lsp';
import type { Workspace } from '../../services/workspace';
import { CPP } from './editor-theme';

type Language = Workspace['language'];

interface Markup {
  kind?: string;
  value: string;
}

interface LspCompletionItem {
  label: string;
  kind?: number;
  detail?: string;
  documentation?: string | Markup;
  sortText?: string;
  filterText?: string;
  insertText?: string;
  insertTextFormat?: number;
  preselect?: boolean;
  textEdit?: { newText: string; range: LspRange } | { newText: string; insert: LspRange; replace: LspRange };
}

interface LspSignatureHelp {
  signatures: { label: string; documentation?: string | Markup; parameters?: { label: string | [number, number]; documentation?: string | Markup }[] }[];
  activeSignature?: number;
  activeParameter?: number;
}

interface LspLocation {
  uri: string;
  range: LspRange;
}

const isMain = (model: Monaco.editor.ITextModel) => model.uri.path === `/${SOURCE}`;

const toRange = (monaco: typeof Monaco, r: LspRange) => new monaco.Range(r.start.line + 1, r.start.character + 1, r.end.line + 1, r.end.character + 1);

const markdown = (doc: string | Markup | undefined): Monaco.IMarkdownString | undefined => {
  if (doc === undefined) return undefined;
  if (typeof doc === 'string') return { value: doc };
  return { value: doc.kind === 'markdown' ? doc.value : `\`\`\`\n${doc.value}\n\`\`\`` };
};

function completionKind(monaco: typeof Monaco, kind: number | undefined) {
  const k = monaco.languages.CompletionItemKind;
  const kinds = [k.Text, k.Method, k.Function, k.Constructor, k.Field, k.Variable, k.Class, k.Interface, k.Module, k.Property, k.Unit, k.Value,
    k.Enum, k.Keyword, k.Snippet, k.Color, k.File, k.Reference, k.Folder, k.EnumMember, k.Constant, k.Struct, k.Event, k.Operator, k.TypeParameter];
  return kinds[(kind ?? 1) - 1] ?? k.Text;
}

function completions(monaco: typeof Monaco, language: () => Language): Monaco.languages.CompletionItemProvider {
  return {
    triggerCharacters: ['.', '>', ':'],
    async provideCompletionItems(model, position, context) {
      if (!isMain(model)) return null;
      const trigger = context.triggerKind === monaco.languages.CompletionTriggerKind.TriggerCharacter ? context.triggerCharacter ?? null : null;
      const result = await language().completion(position.lineNumber, position.column, trigger) as LspCompletionItem[] | { isIncomplete: boolean; items: LspCompletionItem[] } | null;
      if (!result) return null;
      const list = Array.isArray(result) ? { isIncomplete: false, items: result } : result;
      const word = model.getWordUntilPosition(position);
      const fallback = new monaco.Range(position.lineNumber, word.startColumn, position.lineNumber, word.endColumn);
      return {
        incomplete: list.isIncomplete,
        suggestions: list.items.map((item) => {
          const edit = item.textEdit;
          const range = !edit ? fallback : 'range' in edit ? toRange(monaco, edit.range) : { insert: toRange(monaco, edit.insert), replace: toRange(monaco, edit.replace) };
          return {
            label: item.label.trim(),
            kind: completionKind(monaco, item.kind),
            detail: item.detail,
            documentation: markdown(item.documentation),
            insertText: edit?.newText ?? item.insertText ?? item.label.trim(),
            insertTextRules: item.insertTextFormat === 2 ? monaco.languages.CompletionItemInsertTextRule.InsertAsSnippet : undefined,
            filterText: item.filterText,
            sortText: item.sortText,
            preselect: item.preselect,
            range,
          };
        }),
      };
    },
  };
}

export function registerIntelligence(monaco: typeof Monaco, language: () => Language): Monaco.IDisposable {
  const disposables = [
    monaco.languages.registerCompletionItemProvider(CPP, completions(monaco, language)),
    monaco.languages.registerHoverProvider(CPP, {
      async provideHover(model, position) {
        if (!isMain(model)) return null;
        const hover = await language().hover(position.lineNumber, position.column) as { contents: Markup | string; range?: LspRange } | null;
        const contents = hover && markdown(hover.contents);
        if (!hover || !contents?.value) return null;
        return { contents: [contents], range: hover.range && toRange(monaco, hover.range) };
      },
    }),
    monaco.languages.registerSignatureHelpProvider(CPP, {
      signatureHelpTriggerCharacters: ['(', ','],
      signatureHelpRetriggerCharacters: [')'],
      async provideSignatureHelp(model, position) {
        if (!isMain(model)) return null;
        const help = await language().signatureHelp(position.lineNumber, position.column) as LspSignatureHelp | null;
        if (!help?.signatures.length) return null;
        return {
          value: {
            activeSignature: help.activeSignature ?? 0,
            activeParameter: help.activeParameter ?? 0,
            signatures: help.signatures.map((s) => ({
              label: s.label,
              documentation: markdown(s.documentation),
              parameters: (s.parameters ?? []).map((p) => ({ label: p.label, documentation: markdown(p.documentation) })),
            })),
          },
          dispose: () => {},
        };
      },
    }),
    monaco.languages.registerDefinitionProvider(CPP, {
      async provideDefinition(model, position) {
        if (!isMain(model)) return null;
        const found = await language().definition(position.lineNumber, position.column) as LspLocation | LspLocation[] | null;
        const locations = found === null ? [] : Array.isArray(found) ? found : [found];
        return locations.filter((l) => l.uri === CLANGD_URI).map((l) => ({ uri: model.uri, range: toRange(monaco, l.range) }));
      },
    }),
  ];
  return { dispose: () => disposables.forEach((d) => d.dispose()) };
}
