import type { Choice } from '@shared/api/types/Choice';
import { Picture, ZoomButton } from '@shared/ui/Picture';
import { QuestionText } from '@shared/ui/QuestionText';
import { t } from '../i18n';

/** The text and picture of an option, item or match. */
export function OptionContent({ choice }: { choice: Choice }) {
  return (
    <span class="content">
      {choice.text && <QuestionText text={choice.text} phrasing />}
      {choice.image && <Picture image={choice.image} retryLabel={t('picture.retry')} />}
    </span>
  );
}

export function OptionZoom({ choice }: { choice: Choice }) {
  if (!choice.image) return null;
  return <ZoomButton image={choice.image} open={t('picture.open')} close={t('picture.close')} />;
}

/** What to call an item in a spoken label. */
export const choiceName = (choice: Choice, fallback: string) =>
  choice.text || choice.image?.alt || fallback;
