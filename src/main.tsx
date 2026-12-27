import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { startEarly } from './engine/page.js';
import { loadEngine } from './services/engine';
import { workOffline } from './services/offline';
import { deleteOldSaves } from './services/old-saves';
import { MONO_FONT } from './services/platform';
import { createWorkspace } from './services/workspace';
import { App } from './ui/App';
import { importFromAddress } from './ui/problem-actions';
import { Recovery, StartFailure } from './ui/Recovery';
import './ui/styles.css';
import type * as Editors from './ui/widgets/editors.js';

const editors: Promise<typeof Editors> = import('./ui/widgets/editors.js').catch((error: unknown) => {
  const fail = () => { throw error; };
  return { CodeEditor: fail, TemplateEditor: fail };
});

void deleteOldSaves();
document.documentElement.style.setProperty('--mono', MONO_FONT);

const root = createRoot(document.getElementById('root')!);

loadEngine().then(async () => {
  const workspace = createWorkspace();
  window.addEventListener('beforeunload', (e) => {
    if (workspace.wouldLoseWork()) e.preventDefault();
  });
  importFromAddress(workspace);
  const draw = (loaded: typeof Editors | null) => root.render(
    <StrictMode>
      <Recovery workspace={workspace}>
        <App workspace={workspace} editors={loaded} />
      </Recovery>
    </StrictMode>,
  );
  draw(null);
  draw(await editors);
  startEarly(workspace.problem.get);
  void workOffline();
}).catch((error: unknown) => root.render(<StartFailure error={error} />));
