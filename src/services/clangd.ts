import { sameFiles, type Code } from '../core/includes';
import { CLANGD_DIR, CLANGD_FILE, CLANGD_URI, type LspDiagnostic, type LspMessage } from '../core/lsp';
import type { Standard } from '../core/problem';
import type { ClangdMessage, ClangdRequest } from '../core/protocol';
import { clangdArgs } from '../core/toolchain';

interface Listener {
  failed: (message: string) => void;
  diagnostics: (version: number, diagnostics: LspDiagnostic[]) => void;
}

interface Waiting {
  resolve: (result: unknown) => void;
  reject: (error: Error) => void;
}

const HEADER_PAUSE_MS = 1500;

const CAPABILITIES = {
  textDocument: {
    synchronization: { dynamicRegistration: false },
    completion: { completionItem: { snippetSupport: true, documentationFormat: ['markdown', 'plaintext'] }, contextSupport: true },
    hover: { contentFormat: ['markdown', 'plaintext'] },
    signatureHelp: { signatureInformation: { documentationFormat: ['markdown', 'plaintext'], parameterInformation: { labelOffsetSupport: true } } },
    definition: { linkSupport: false },
    publishDiagnostics: { versionSupport: true },
  },
};

const database = (std: Standard) => ({
  [CLANGD_FILE]: { workingDirectory: CLANGD_DIR, compilationCommand: clangdArgs(std, CLANGD_FILE, CLANGD_DIR) },
});

const at = (line: number, column: number) => ({ textDocument: { uri: CLANGD_URI }, position: { line: line - 1, character: column - 1 } });

export function startClangd({ std, source, files }: Code, on: Listener) {
  const w = new Worker(new URL('../workers/clangd.worker.ts', import.meta.url), { type: 'module' });
  const waiting = new Map<number, Waiting>();
  let nextId = 0;
  let version = 0;
  let opened = false;
  let text = source;
  let included = files;
  let written = files;
  let headerTimer: ReturnType<typeof setTimeout> | undefined;
  let stopped = false;

  const post = (request: ClangdRequest) => w.postMessage(request);

  const send = (message: LspMessage) => post({ type: 'lsp', message: { jsonrpc: '2.0', ...message } });

  const fail = (message: string) => {
    if (stopped) return;
    stop();
    on.failed(message);
  };

  function stop() {
    stopped = true;
    clearTimeout(headerTimer);
    w.terminate();
    for (const { reject } of waiting.values()) reject(new Error('clangd stopped'));
    waiting.clear();
  }

  const request = (method: string, params: unknown): Promise<unknown> => {
    if (stopped) return Promise.reject(new Error('clangd stopped'));
    const id = ++nextId;
    return new Promise((resolve, reject) => {
      waiting.set(id, { resolve, reject });
      send({ id, method, params });
    });
  };

  const notify = (method: string, params: unknown) => {
    if (!stopped) send({ method, params });
  };

  const update = () => {
    clearTimeout(headerTimer);
    const forceRebuild = !sameFiles(included, written);
    if (forceRebuild) {
      written = included;
      post({ type: 'files', files: included });
    }
    if (opened) notify('textDocument/didChange', { textDocument: { uri: CLANGD_URI, version: ++version }, contentChanges: [{ text }], ...(forceRebuild && { forceRebuild }) });
  };

  w.onmessage = (e: MessageEvent<ClangdMessage>) => {
    const m = e.data;
    if (m.type === 'failed') return fail(m.message);
    const { message } = m;
    if (message.method === undefined && typeof message.id === 'number') {
      const pending = waiting.get(message.id);
      waiting.delete(message.id);
      if (message.error) pending?.reject(new Error(message.error.message));
      else pending?.resolve(message.result ?? null);
    } else if (message.method !== undefined && message.id !== undefined) {
      send({ id: message.id, result: null });
    } else if (message.method === 'textDocument/publishDiagnostics') {
      const params = message.params as { uri: string; version?: number; diagnostics: LspDiagnostic[] };
      if (params.uri === CLANGD_URI && params.version !== undefined) on.diagnostics(params.version, params.diagnostics);
    }
  };
  w.onerror = (e) => fail(e.message || 'the clangd worker crashed');

  post({ type: 'files', files: included });
  request('initialize', {
    processId: null,
    rootUri: `file://${CLANGD_DIR}`,
    capabilities: CAPABILITIES,
    initializationOptions: { compilationDatabaseChanges: database(std), fallbackFlags: clangdArgs(std, CLANGD_FILE, CLANGD_DIR).slice(1, -2) },
  }).then(() => {
    notify('initialized', {});
    opened = true;
    notify('textDocument/didOpen', { textDocument: { uri: CLANGD_URI, languageId: 'cpp', version: ++version, text } });
  }, (err: unknown) => fail(String((err as Error)?.message ?? err)));

  return {
    version: () => version,

    change(next: Code) {
      const onlyHeaders = next.source === text && !sameFiles(next.files, included);
      text = next.source;
      included = next.files;
      if (!onlyHeaders) return update();
      clearTimeout(headerTimer);
      headerTimer = setTimeout(update, HEADER_PAUSE_MS);
    },

    standard(next: Standard) {
      notify('workspace/didChangeConfiguration', { settings: { compilationDatabaseChanges: database(next) } });
    },

    completion: (line: number, column: number, trigger: string | null) =>
      request('textDocument/completion', { ...at(line, column), context: trigger ? { triggerKind: 2, triggerCharacter: trigger } : { triggerKind: 1 } }),

    hover: (line: number, column: number) => request('textDocument/hover', at(line, column)),

    signatureHelp: (line: number, column: number) => request('textDocument/signatureHelp', at(line, column)),

    definition: (line: number, column: number) => request('textDocument/definition', at(line, column)),

    stop,
  };
}

export type Clangd = ReturnType<typeof startClangd>;
