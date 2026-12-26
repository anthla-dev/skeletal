import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { startEarly } from './services/early-start';
import { loadEngine } from './services/engine';
import { workOffline } from './services/offline';
import { deleteOldSaves } from './services/old-saves';
import { DEFAULT_FONT_SIZE, MONO_FONT } from './services/platform';
import { createWorkspace } from './services/workspace';
import { App } from './ui/App';
import { importFromAddress } from './ui/problem-actions';
import { Recovery, StartFailure } from './ui/Recovery';
import './ui/styles.css';
import { setupMonaco } from './ui/widgets/monaco';

const FONT_WAIT_MS = 1000;

void deleteOldSaves();
document.documentElement.style.setProperty('--mono', MONO_FONT);

const editorFont = Promise.race([
  document.fonts?.load(`${DEFAULT_FONT_SIZE}px ${MONO_FONT}`).catch(() => undefined),
  new Promise((resolve) => setTimeout(resolve, FONT_WAIT_MS)),
]);

const root = createRoot(document.getElementById('root')!);

Promise.all([loadEngine(), editorFont]).then(() => {
  setupMonaco();
  const workspace = createWorkspace();
  window.addEventListener('beforeunload', (e) => {
    if (workspace.wouldLoseWork()) e.preventDefault();
  });
  importFromAddress(workspace);
  root.render(
    <StrictMode>
      <Recovery workspace={workspace}>
        <App workspace={workspace} />
      </Recovery>
    </StrictMode>,
  );
  void startEarly(workspace.problem.get);
  void workOffline();
}).catch((error: unknown) => root.render(<StartFailure error={error} />));
