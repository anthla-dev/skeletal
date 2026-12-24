import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { deleteOldSaves } from './services/old-saves';
import { DEFAULT_FONT_SIZE, MONO_FONT } from './services/platform';
import { createWorkspace } from './services/workspace';
import { App } from './ui/App';
import './ui/styles.css';
import { setupMonaco } from './ui/widgets/monaco';

const FONT_WAIT_MS = 1000;

void deleteOldSaves();
setupMonaco();
document.documentElement.style.setProperty('--mono', MONO_FONT);

const editorFont = Promise.race([
  document.fonts?.load(`${DEFAULT_FONT_SIZE}px ${MONO_FONT}`).catch(() => undefined),
  new Promise((resolve) => setTimeout(resolve, FONT_WAIT_MS)),
]);

editorFont.then(() => {
  createRoot(document.getElementById('root')!).render(
    <StrictMode>
      <App workspace={createWorkspace()} />
    </StrictMode>,
  );
});
