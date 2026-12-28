import type { ComponentChildren } from 'preact';
import { t } from '../i18n';
import { errorText } from './errors';
import type { Load } from './useLoad';

/** The title row every screen starts with. */
export function PageHead({ title, children }: { title: string; children?: ComponentChildren }) {
  return (
    <div class="page-head">
      <h1>{title}</h1>
      {children && <div class="page-head__actions">{children}</div>}
    </div>
  );
}

export function Loading() {
  return (
    <p class="status-line" role="status">
      {t('common.loading')}
    </p>
  );
}

export function Failed({ error, retry }: { error: unknown; retry?: () => void }) {
  return (
    <div class="status-line" role="alert">
      <p>{errorText(error)}</p>
      {retry && (
        <button type="button" class="btn" onClick={retry}>
          {t('common.retry')}
        </button>
      )}
    </div>
  );
}

export function Loaded<T>(props: {
  load: Load<T> & { reload: () => void };
  children: (data: T) => ComponentChildren;
}) {
  const { load, children } = props;
  if (load.state === 'loading') return <Loading />;
  if (load.state === 'error') return <Failed error={load.error} retry={load.reload} />;
  return <>{children(load.data)}</>;
}
