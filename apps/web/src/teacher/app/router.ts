import { signal } from '@preact/signals';
import { BASE, parseRoute } from './routes';

const read = () => parseRoute(location.pathname, location.search);

export const route = signal(read());

export function navigate(to: string, replace = false) {
  // The mock flag has to survive navigation during development.
  const url = new URL(to, location.origin);
  if (import.meta.env.DEV && new URLSearchParams(location.search).has('mock')) {
    url.search = url.search ? `${url.search}&mock` : '?mock';
  }
  history[replace ? 'replaceState' : 'pushState'](null, '', url.pathname + url.search);
  route.value = read();
  scrollTo(0, 0);
}

/** Lets ordinary links navigate without reloading the page. */
export function startRouter(): () => void {
  const onPop = () => {
    route.value = read();
  };
  const onClick = (event: MouseEvent) => {
    if (event.defaultPrevented || event.button !== 0) return;
    if (event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return;
    const anchor = (event.target as Element | null)?.closest('a');
    if (!anchor || anchor.target || anchor.hasAttribute('download')) return;
    const href = anchor.getAttribute('href');
    if (!href || !(href === BASE || href.startsWith(`${BASE}/`) || href.startsWith(`${BASE}?`))) {
      return;
    }
    event.preventDefault();
    navigate(href);
  };
  addEventListener('popstate', onPop);
  document.addEventListener('click', onClick);
  route.value = read();
  return () => {
    removeEventListener('popstate', onPop);
    document.removeEventListener('click', onClick);
  };
}
