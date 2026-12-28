import type { LinkStatus } from '@shared/lib/socket';
import { Mark } from '@shared/ui/Mark';
import type { ComponentChildren } from 'preact';
import { useEffect, useState } from 'preact/hooks';
import { t } from '../i18n';
import './shell.css';

interface Props {
  title: ComponentChildren;
  trailing?: ComponentChildren;
  footer?: ComponentChildren;
  aside?: ComponentChildren;
  link?: LinkStatus;
  onRetry?(): void;
  children: ComponentChildren;
}

/** The frame of every screen after joining: a slim header, content, a bottom bar. */
export function Shell({ title, trailing, footer, aside, link, onRetry, children }: Props) {
  return (
    <div class={aside ? 'shell shell--aside' : 'shell'}>
      <header class="topbar">
        <span class="topbar__mark">
          <Mark size={22} />
        </span>
        <span class="topbar__title">{title}</span>
        {trailing}
      </header>
      {link && <LinkNotice link={link} onRetry={onRetry} />}
      <div class="shell__body">
        <main class="shell__main">{children}</main>
        {aside && <aside class="shell__aside">{aside}</aside>}
      </div>
      {footer && <footer class="bottombar">{footer}</footer>}
    </div>
  );
}

/** Says when the connection has been down long enough to matter. */
function LinkNotice({ link, onRetry }: { link: LinkStatus; onRetry?(): void }) {
  const down = link === 'connecting';
  const [show, setShow] = useState(false);

  useEffect(() => {
    if (!down) return setShow(false);
    // A blink while the phone wakes up is not worth a message.
    const timer = setTimeout(() => setShow(true), 1500);
    return () => clearTimeout(timer);
  }, [down]);

  return (
    <div role="status">
      {show && (
        <div class="notice notice--warn notice--bar">
          <span>{t('link.lost')}</span>
          {onRetry && (
            <button type="button" class="btn" onClick={onRetry}>
              {t('link.retry')}
            </button>
          )}
        </div>
      )}
    </div>
  );
}

/** A screen that only says something: waiting, submitted, removed. */
export function Statement(props: {
  title: string;
  children?: ComponentChildren;
  actions?: ComponentChildren;
}) {
  return (
    <div class="statement">
      <h1>{props.title}</h1>
      {props.children}
      {props.actions && <div class="statement__actions">{props.actions}</div>}
    </div>
  );
}
