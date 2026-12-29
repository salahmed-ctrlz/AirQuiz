import type { ImageRef } from '@shared/api/types/ImageRef';
import { useEffect, useRef, useState } from 'preact/hooks';
import './Picture.css';

let resolve = (id: string) => `/media/${id}`;

/** Lets the development mock and previews serve images from somewhere else. */
export function setMediaResolver(resolver: (id: string) => string): void {
  resolve = resolver;
}

export function mediaUrl(id: string): string {
  return resolve(id);
}

interface ZoomProps {
  image: ImageRef;
  open: string;
  close: string;
}

interface Props {
  image: ImageRef;
  /** Shown if the file cannot be fetched; the tap tries again. */
  retryLabel: string;
  /** With both labels the picture can be opened full screen. */
  zoom?: { open: string; close: string };
}

export function Picture({ image, zoom, retryLabel }: Props) {
  const [failed, setFailed] = useState(false);
  const [open, setOpen] = useState(false);
  const src = mediaUrl(image.id);
  // Attributes reserve the right space before the file arrives.
  const picture = (
    <img src={src} alt={image.alt} width={image.width} height={image.height} decoding="async" />
  );

  if (failed) {
    return (
      <button type="button" class="picture picture--failed" onClick={() => setFailed(false)}>
        {image.alt && <span dir="auto">{image.alt}</span>}
        <span>{retryLabel}</span>
      </button>
    );
  }
  return (
    <div class="picture" onErrorCapture={() => setFailed(true)}>
      {zoom ? (
        <button type="button" class="picture__button" onClick={() => setOpen(true)}>
          {picture}
          <span class="picture__hint">{zoom.open}</span>
        </button>
      ) : (
        picture
      )}
      {zoom && open && (
        <Zoomed image={image} src={src} closeLabel={zoom.close} onClose={() => setOpen(false)} />
      )}
    </div>
  );
}

/** A text button that opens a picture full screen, for pictures inside another control. */
export function ZoomButton({ image, open: openLabel, close }: ZoomProps) {
  const [open, setOpen] = useState(false);
  return (
    <>
      <button type="button" class="picture__zoom" onClick={() => setOpen(true)}>
        {openLabel}
        {image.alt && <span class="sr-only">: {image.alt}</span>}
      </button>
      {open && (
        <Zoomed
          image={image}
          src={mediaUrl(image.id)}
          closeLabel={close}
          onClose={() => setOpen(false)}
        />
      )}
    </>
  );
}

function Zoomed(props: { image: ImageRef; src: string; closeLabel: string; onClose(): void }) {
  const close = useRef<HTMLButtonElement>(null);
  const [full, setFull] = useState(false);

  useEffect(() => {
    const before = document.activeElement as HTMLElement | null;
    close.current?.focus();
    return () => before?.focus();
  }, []);

  return (
    <div
      class="zoom"
      role="dialog"
      aria-modal="true"
      aria-label={props.image.alt || props.closeLabel}
      onKeyDown={(e) => {
        if (e.key === 'Escape') props.onClose();
        // The close button is the only stop inside the dialog.
        if (e.key === 'Tab') e.preventDefault();
      }}
    >
      <button ref={close} type="button" class="btn zoom__close" onClick={props.onClose}>
        {props.closeLabel}
      </button>
      {/* Scrolls when enlarged; the browser's own pinch zoom works on top. */}
      <div class="zoom__area">
        {/* biome-ignore lint/a11y/useKeyWithClickEvents: a pointer shortcut; keyboard users scroll the area */}
        <img
          src={props.src}
          alt={props.image.alt}
          class={full ? 'zoom__image zoom__image--full' : 'zoom__image'}
          onClick={() => setFull(!full)}
        />
      </div>
    </div>
  );
}
