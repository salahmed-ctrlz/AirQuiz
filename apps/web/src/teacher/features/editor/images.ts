export const MAX_SIDE = 1600;
const QUALITY = 0.82;

/** Shrinks to fit within `max` on the longer side. Never enlarges. */
export function fitWithin(width: number, height: number, max = MAX_SIDE) {
  const scale = Math.min(1, max / Math.max(width, height));
  return {
    width: Math.max(1, Math.round(width * scale)),
    height: Math.max(1, Math.round(height * scale)),
  };
}

export class UnreadableImage extends Error {}

const encode = (canvas: HTMLCanvasElement, type: string) =>
  new Promise<Blob | null>((done) => canvas.toBlob(done, type, QUALITY));

/**
 * Redraws a photo before upload. That keeps files small for phones on a busy
 * network and leaves the camera's EXIF data, location included, behind.
 */
export async function prepareImage(file: Blob): Promise<Blob> {
  let bitmap: ImageBitmap;
  try {
    bitmap = await createImageBitmap(file, { imageOrientation: 'from-image' });
  } catch {
    throw new UnreadableImage();
  }
  const { width, height } = fitWithin(bitmap.width, bitmap.height);
  const canvas = document.createElement('canvas');
  canvas.width = width;
  canvas.height = height;
  const context = canvas.getContext('2d');
  if (!context) throw new UnreadableImage();
  context.drawImage(bitmap, 0, 0, width, height);

  const webp = await encode(canvas, 'image/webp');
  // Older WebKit answers with PNG when it cannot write WebP.
  if (webp?.type === 'image/webp') {
    bitmap.close();
    return webp;
  }
  // JPEG has no transparency, which would otherwise turn black.
  context.fillStyle = '#fff';
  context.fillRect(0, 0, width, height);
  context.drawImage(bitmap, 0, 0, width, height);
  bitmap.close();
  const jpeg = await encode(canvas, 'image/jpeg');
  if (!jpeg) throw new UnreadableImage();
  return jpeg;
}
