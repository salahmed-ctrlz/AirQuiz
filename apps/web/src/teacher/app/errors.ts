import { ApiFailure } from '@shared/api/client';
import { t } from '../i18n';

export function errorText(error: unknown): string {
  return error instanceof ApiFailure ? t(`error.${error.code}`) : t('error.internal');
}
