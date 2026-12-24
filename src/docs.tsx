import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { MONO_FONT } from './services/platform';
import { DocsPage } from './ui/docs/DocsPage';
import './ui/styles.css';
import './ui/docs/docs.css';

document.documentElement.style.setProperty('--mono', MONO_FONT);

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <DocsPage />
  </StrictMode>,
);
