import { signal } from '@preact/signals';

export type ThemeChoice = 'system' | 'light' | 'dark';

const KEY = 'airquiz.theme';
const dark = matchMedia('(prefers-color-scheme: dark)');

function saved(): ThemeChoice {
  try {
    const value = localStorage.getItem(KEY);
    if (value === 'light' || value === 'dark') return value;
  } catch {
    // Storage can be blocked; follow the system.
  }
  return 'system';
}

export const theme = signal<ThemeChoice>(saved());

export function applyTheme() {
  const choice = theme.value;
  const resolved = choice === 'system' ? (dark.matches ? 'dark' : 'light') : choice;
  document.documentElement.dataset.theme = resolved;
}

export function setTheme(choice: ThemeChoice) {
  theme.value = choice;
  try {
    localStorage.setItem(KEY, choice);
  } catch {
    // Applies for this visit only.
  }
  applyTheme();
}

dark.addEventListener('change', applyTheme);
