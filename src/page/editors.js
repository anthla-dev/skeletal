import { KeyCode, KeyMod, MarkerSeverity, Uri, editor as monaco } from 'monaco-editor';
import EditorWorker from 'monaco-editor/editor/editor.worker?worker';
import { cssValue } from './css.js';
import { THEME, registerTheme } from './editor-theme.js';
import { end, keep } from './life.js';

export { answerQuestions } from './language.js';

const SIZE_WAIT_MS = 1000;
const LEAST_LINES = 3;

const COMMANDS = {
  run: ['Run all cases', KeyMod.CtrlCmd | KeyCode.Enter],
  rerun: ['Rerun the cases that failed', KeyMod.CtrlCmd | KeyMod.Shift | KeyCode.Enter],
  save: ['Download the code', KeyMod.CtrlCmd | KeyCode.KeyS],
};

const ALWAYS = {
  theme: THEME,
  model: null,
  fontFamily: cssValue('--mono'),
  fontWeight: 'normal',
  letterSpacing: 0,
  fontLigatures: false,
  insertSpaces: true,
  detectIndentation: false,
  folding: true,
  showFoldingControls: 'mouseover',
  lineNumbersMinChars: 3,
  overviewRulerLanes: 3,
  lineDecorationsWidth: 10,
  editContext: false,
  automaticLayout: true,
  padding: { top: 0, bottom: 0 },
  renderLineHighlight: 'line',
  renderWhitespace: 'selection',
  bracketPairColorization: { enabled: true },
  guides: { indentation: true, bracketPairs: false },
  cursorBlinking: 'blink',
  cursorStyle: 'line',
  scrollbar: { useShadows: false, verticalScrollbarSize: 14, horizontalScrollbarSize: 10 },
  overviewRulerBorder: true,
  smoothScrolling: false,
};

const optionsFrom = ({ autocomplete, closesBrackets, fontSize, lineHeight, tabSize, wraps }) => ({
  fontSize,
  lineHeight,
  tabSize,
  wordWrap: wraps ? 'on' : 'off',
  quickSuggestions: autocomplete ? { other: 'on', comments: 'off', strings: 'off' } : false,
  suggestOnTriggerCharacters: autocomplete,
  wordBasedSuggestions: autocomplete ? 'matchingDocuments' : 'off',
  snippetSuggestions: autocomplete ? 'inline' : 'none',
  parameterHints: { enabled: autocomplete },
  autoClosingBrackets: closesBrackets ? 'languageDefined' : 'never',
  autoClosingQuotes: closesBrackets ? 'languageDefined' : 'never',
});

self.MonacoEnvironment = { getWorker: () => new EditorWorker() };
registerTheme();

const nothingHasTheFocus = () => !document.activeElement || document.activeElement === document.body;

function whenSized(editor, act) {
  const isRoomy = () => editor.getLayoutInfo().height >= LEAST_LINES * editor.getOption(monaco.EditorOption.lineHeight);
  if (isRoomy()) return act();
  const go = () => {
    sizes.dispose();
    clearTimeout(timer);
    act();
  };
  const sizes = editor.onDidLayoutChange(() => isRoomy() && go());
  const timer = setTimeout(go, SIZE_WAIT_MS);
}

function reportCursor(editor, moved) {
  let frame = 0;
  const report = () => {
    cancelAnimationFrame(frame);
    frame = requestAnimationFrame(() => {
      const model = editor.getModel();
      if (model) moved(model.getOffsetAt(editor.getPosition()));
    });
  };
  editor.onDidChangeCursorSelection(report);
  editor.onDidChangeModelContent(report);
  editor.onDidChangeModel(report);
}

export function openEditor(host, isMain, changed, moved, told) {
  const roomy = { glyphMargin: isMain, stickyScroll: { enabled: isMain }, scrollBeyondLastLine: isMain, fixedOverflowWidgets: isMain };
  const editor = monaco.create(host, { ...ALWAYS, ...roomy });
  const files = new Map();
  let shown = null;
  let tabSize = 0;
  let isQuiet = false;

  const quietly = (change) => {
    isQuiet = true;
    change();
    isQuiet = false;
  };

  const tidy = (model) => {
    model.updateOptions({ tabSize, indentSize: tabSize, insertSpaces: true });
    model.setEOL(monaco.EndOfLineSequence.LF);
  };

  const replace = (range, text) => {
    editor.executeEdits('', [{ range, text, forceMoveMarkers: true }]);
    editor.pushUndoStop();
  };

  const write = (text) => {
    const model = editor.getModel();
    if (model.getValue() !== text) quietly(() => replace(model.getFullModelRange(), text));
  };

  const fileAt = (path, language, text) => {
    const known = files.get(path);
    if (known) return known;
    const file = { model: monaco.createModel(text, language, Uri.parse(path)), view: null };
    files.set(path, file);
    tidy(file.model);
    return file;
  };

  editor.onDidChangeModelContent(() => {
    if (!isQuiet) changed(editor.getValue());
  });
  if (isMain) {
    reportCursor(editor, moved);
    for (const [name, [label, key]] of Object.entries(COMMANDS)) {
      editor.addAction({ id: `skeletal.${name}`, label, keybindings: [key], run: () => told(name) });
    }
  }
  keep(editor, () => {
    editor.dispose();
    for (const { model } of files.values()) model.dispose();
  });

  return {
    write,
    show(path, language, text) {
      if (shown) shown.view = editor.saveViewState();
      shown = fileAt(path, language, text);
      editor.setModel(shown.model);
      editor.restoreViewState(shown.view);
      write(text);
    },
    cut(units) {
      const model = editor.getModel();
      const { lineNumber, column } = model.getPositionAt(units);
      quietly(() => replace(model.getFullModelRange().setStartPosition(lineNumber, column), ''));
    },
    reset(text) {
      quietly(() => {
        shown.model.setValue(text);
        tidy(shown.model);
      });
    },
    forget(path) {
      files.get(path)?.model.dispose();
      files.delete(path);
    },
    configure(options) {
      const wanted = JSON.parse(options);
      tabSize = wanted.tabSize;
      editor.updateOptions({ ...optionsFrom(wanted), minimap: { enabled: isMain && wanted.minimap } });
      for (const { model } of files.values()) tidy(model);
    },
    mark(markers) {
      const model = editor.getModel();
      const endOf = (line) => model.getLineMaxColumn(Math.min(line, model.getLineCount()));
      monaco.setModelMarkers(model, 'skeletal', JSON.parse(markers).map(({ line, column, endLine, endColumn, message, isWarning }) => ({
        startLineNumber: line,
        startColumn: column,
        endLineNumber: endLine,
        endColumn: endColumn ?? endOf(line),
        message,
        severity: isWarning ? MarkerSeverity.Warning : MarkerSeverity.Error,
      })));
    },
    reveal(line, column, isPolite) {
      whenSized(editor, () => {
        const model = editor.getModel();
        if (!model) return;
        const lineNumber = Math.min(Math.max(1, line), model.getLineCount());
        editor.setPosition({ lineNumber, column: Math.min(column, model.getLineMaxColumn(lineNumber)) });
        editor.revealLineInCenterIfOutsideViewport(lineNumber);
        if (!isPolite || nothingHasTheFocus()) editor.focus();
      });
    },
    focus: () => editor.focus(),
    close: () => end(editor),
  };
}
