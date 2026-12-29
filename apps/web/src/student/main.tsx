import '@shared/styles/fonts.css';
import '@shared/styles/tokens.css';
import '@shared/styles/base.css';
import '@shared/styles/controls.css';
import { render } from 'preact';
import { App } from './App';
import { init } from './i18n';

function followSystemTheme() {
  const dark = window.matchMedia('(prefers-color-scheme: dark)');
  const apply = () => {
    document.documentElement.dataset.theme = dark.matches ? 'dark' : 'light';
  };
  apply();
  dark.addEventListener?.('change', apply);
}

async function start() {
  followSystemTheme();
  if (import.meta.env.DEV) {
    const scenario = new URLSearchParams(location.search).get('mock');
    if (scenario !== null) (await import('./dev/mock')).install(scenario);
  }
  await init();
  const root = document.getElementById('app');
  if (!root) return;
  root.textContent = '';
  render(<App />, root);
}

void start();
