import { ConfirmHost } from '@shared/ui/Confirm';
import { ToastHost } from '@shared/ui/Toast';
import { lazy, Suspense } from 'preact/compat';
import { useEffect } from 'preact/hooks';
import { QuizList } from '../features/quizzes/QuizList';
import { SharePanel } from '../features/share/SharePanel';
import { t } from '../i18n';
import { Setup, SignIn } from './AuthScreens';
import { auth, authError, loadAuth } from './auth';
import { refreshNetwork, sharePanelOpen } from './network';
import { Failed, Loading } from './Page';
import { route, startRouter } from './router';
import { paths, type Route } from './routes';
import { Shell } from './Shell';
import { startTeachSocket } from './teachSocket';

const Editor = lazy(() => import('../features/editor/EditorScreen'));
const Sessions = lazy(() => import('../features/sessions/SessionList'));
const NewSession = lazy(() => import('../features/sessions/NewSession'));
const Run = lazy(() => import('../features/run/RunScreen'));
const Report = lazy(() => import('../features/report/ReportScreen'));
const Projector = lazy(() => import('../features/projector/Projector'));
const Settings = lazy(() => import('../features/settings/SettingsScreen'));
const About = lazy(() => import('../features/settings/About'));

function Screen({ at }: { at: Route }) {
  switch (at.name) {
    case 'quizzes':
      return <QuizList />;
    case 'editor':
      return <Editor key={at.id} id={at.id} />;
    case 'sessions':
      return <Sessions />;
    case 'newSession':
      return <NewSession quizId={at.quizId} />;
    case 'session':
      return <Run key={at.id} id={at.id} />;
    case 'report':
      return <Report key={at.id} id={at.id} />;
    case 'settings':
      return <Settings />;
    case 'about':
      return <About />;
    default:
      return (
        <div class="status-line">
          <p>{t('notFound.title')}</p>
          <a class="btn" href={paths.quizzes()}>
            {t('notFound.home')}
          </a>
        </div>
      );
  }
}

function SignedIn() {
  useEffect(() => {
    refreshNetwork();
    return startTeachSocket();
  }, []);

  const at = route.value;
  // The projector shows nothing but what the room may see: no bar, no panels.
  if (at.name === 'projector') {
    return (
      <Suspense fallback={<Loading />}>
        <Projector id={at.id} />
      </Suspense>
    );
  }
  return (
    <Shell>
      <Suspense fallback={<Loading />}>
        <Screen at={at} />
      </Suspense>
      {sharePanelOpen.value && <SharePanel />}
    </Shell>
  );
}

export function App() {
  useEffect(() => {
    loadAuth();
    return startRouter();
  }, []);

  const status = auth.value;
  let body = <Loading />;
  if (authError.value) body = <Failed error={authError.value} retry={loadAuth} />;
  else if (status?.needs_setup) body = <Setup />;
  else if (status && !status.user) body = <SignIn />;
  else if (status) body = <SignedIn />;

  return (
    <>
      {body}
      <ConfirmHost />
      <ToastHost />
    </>
  );
}
