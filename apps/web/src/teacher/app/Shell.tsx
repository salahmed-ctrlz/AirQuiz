import { Mark } from '@shared/ui/Mark';
import type { ComponentChildren } from 'preact';
import { ShareControl } from '../features/share/ShareControl';
import { t } from '../i18n';
import { route } from './router';
import { paths } from './routes';

function Sections() {
  const name = route.value.name;
  const items = [
    { href: paths.quizzes(), label: t('nav.quizzes'), on: name === 'quizzes' || name === 'editor' },
    {
      href: paths.sessions(),
      label: t('nav.sessions'),
      on: ['sessions', 'newSession', 'session', 'report'].includes(name),
    },
    {
      href: paths.settings(),
      label: t('nav.settings'),
      on: name === 'settings' || name === 'about',
    },
  ];
  return (
    <nav class="sections" aria-label={t('nav.label')}>
      {items.map((item) => (
        <a key={item.href} href={item.href} aria-current={item.on ? 'page' : undefined}>
          {item.label}
        </a>
      ))}
    </nav>
  );
}

export function Shell({ children }: { children: ComponentChildren }) {
  return (
    <>
      <a class="skip" href="#content">
        {t('nav.skip')}
      </a>
      <header class="topbar">
        <a class="topbar__mark" href={paths.quizzes()}>
          <Mark size={24} />
          <span>AirQuiz</span>
        </a>
        <Sections />
        <ShareControl />
      </header>
      <main id="content" class="content">
        {children}
      </main>
    </>
  );
}
