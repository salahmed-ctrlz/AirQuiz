import type { ImageRef } from '@shared/api/types/ImageRef';
import { mediaUrl } from '@shared/ui/Picture';
import { toast } from '@shared/ui/Toast';
import { useState } from 'preact/hooks';
import { api } from '../../app/api';
import { errorText } from '../../app/errors';
import { t } from '../../i18n';
import { prepareImage, UnreadableImage } from './images';

export async function uploadImage(file: Blob): Promise<ImageRef | null> {
  try {
    return await api.uploadImage(await prepareImage(file));
  } catch (error) {
    const text = error instanceof UnreadableImage ? t('image.unreadable') : errorText(error);
    toast({ text, tone: 'error' });
    return null;
  }
}

export const firstImage = (list: FileList | null | undefined) =>
  [...(list ?? [])].find((file) => file.type.startsWith('image/'));

/** The thumbnail and description of an attached picture. */
export function ImageEntry(props: { image: ImageRef; onChange: (image: ImageRef | null) => void }) {
  const { image, onChange } = props;
  return (
    <div class="picture-entry">
      <img src={mediaUrl(image.id)} alt="" width={image.width} height={image.height} />
      <label class="picture-entry__alt">
        <span>{t('image.alt')}</span>
        <input
          class="input"
          dir="auto"
          value={image.alt}
          onInput={(e) => onChange({ ...image, alt: e.currentTarget.value })}
        />
        {!image.alt.trim() && <span class="nudge">{t('image.altNudge')}</span>}
      </label>
      <button type="button" class="btn btn--quiet" onClick={() => onChange(null)}>
        {t('image.remove')}
      </button>
    </div>
  );
}

/** The question's picture: file, camera, drop or paste. */
export function ImageField(props: {
  image: ImageRef | null;
  onChange: (image: ImageRef | null) => void;
}) {
  const [busy, setBusy] = useState(false);
  const [over, setOver] = useState(false);
  const camera = matchMedia('(pointer: coarse)').matches;

  const take = async (file: File | undefined) => {
    if (!file) return;
    setBusy(true);
    const image = await uploadImage(file);
    setBusy(false);
    if (image) props.onChange({ ...image, alt: props.image?.alt ?? image.alt });
  };
  const picker = (label: string, capture?: 'environment') => (
    <label class="btn file-button">
      {label}
      <input
        type="file"
        class="sr-only"
        accept="image/*"
        capture={capture}
        onChange={(e) => {
          take(firstImage(e.currentTarget.files));
          e.currentTarget.value = '';
        }}
      />
    </label>
  );

  return (
    // biome-ignore lint/a11y/noStaticElementInteractions: dropping a file is a shortcut for the button inside.
    <div
      class="picture-field"
      data-over={over ? 'true' : undefined}
      onDragOver={(e) => {
        e.preventDefault();
        setOver(true);
      }}
      onDragLeave={() => setOver(false)}
      onDrop={(e) => {
        e.preventDefault();
        setOver(false);
        take(firstImage(e.dataTransfer?.files));
      }}
    >
      {props.image && <ImageEntry image={props.image} onChange={props.onChange} />}
      <div class="row">
        {picker(props.image ? t('image.replace') : t('image.add'))}
        {camera && picker(t('image.camera'), 'environment')}
        <span class="muted hint-small">{busy ? t('image.uploading') : t('image.hint')}</span>
      </div>
    </div>
  );
}
