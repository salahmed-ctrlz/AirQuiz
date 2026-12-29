import '@shared/styles/fonts.css';
import '@shared/styles/tokens.css';
import '@shared/styles/base.css';
import '@shared/styles/controls.css';
import '@shared/ui/ui.css';
import './app/app.css';
import { render } from 'preact';
import { App } from './app/App';
import { applyTheme } from './app/theme';
import { i18n } from './i18n';

async function start() {
  if (import.meta.env.DEV && new URLSearchParams(location.search).has('mock')) {
    const mock = await import('./dev/install');
    mock.install();
  }
  applyTheme();
  await i18n.init();
  const root = document.getElementById('app');
  if (root) render(<App />, root);
}

start();
