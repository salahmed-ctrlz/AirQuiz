import { effect } from '@preact/signals';
import type { ImageRef } from '@shared/api/types/ImageRef';
import type { PaperQuestion } from '@shared/api/types/PaperQuestion';
import { mediaUrl } from '@shared/ui/Picture';
import type { Play } from './state/play';

export function imagesOf(question: PaperQuestion): ImageRef[] {
  let choices: { image: ImageRef | null }[] = [];
  if ('options' in question) choices = question.options;
  else if ('items' in question) choices = question.items;
  else if (question.type === 'matching') choices = [...question.left, ...question.right];
  return [question, ...choices].flatMap((c) => c.image ?? []);
}

/**
 * Fetches every picture as soon as the paper arrives, so a Wi-Fi drop later
 * does not leave a question without its diagram. Returns a stop function.
 */
export function preloadImages(play: Play): () => void {
  // Held so the decoded files are not thrown away before they are shown.
  const held = new Map<string, HTMLImageElement>();
  return effect(() => {
    const questions = play.paper.value ?? (play.live.value ? [play.live.value.question] : []);
    for (const image of questions.flatMap(imagesOf)) {
      if (held.has(image.id)) continue;
      const element = new Image();
      // A failed fetch is tried again with the next paper.
      element.onerror = () => held.delete(image.id);
      element.src = mediaUrl(image.id);
      held.set(image.id, element);
    }
  });
}
