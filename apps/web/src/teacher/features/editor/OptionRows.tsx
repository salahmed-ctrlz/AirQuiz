import type { Choice } from '@shared/api/types/Choice';
import type { Issue } from '@shared/api/types/Issue';
import { letterFor } from '@shared/lib/letters';
import { Bubble } from '@shared/ui/Bubble';
import { IconClose, IconDown, IconImage, IconPlus, IconUp } from '@shared/ui/icons';
import { useRef, useState } from 'preact/hooks';
import { t } from '../../i18n';
import { moveItem, pastedLines } from './edits';
import { firstImage, ImageEntry, uploadImage } from './ImageField';
import { issueAt } from './issues';
import { newChoice } from './model';

interface Props {
  /** The question's text, which decides the alphabet of the letters. */
  prompt: string;
  choices: Choice[];
  /** Where these choices sit in the server's issue paths, e.g. `questions.2.options`. */
  path: string;
  issues: Issue[];
  onChange: (choices: Choice[], key?: string) => void;
  /** Present when options can be marked correct. */
  marking?: {
    correct: string[];
    several: boolean;
    toggle: (id: string) => void;
  };
  /** Present for ordering: numbered rows with move buttons. */
  ordered?: boolean;
  least: number;
}

export function OptionRows(props: Props) {
  const { prompt, choices, onChange, marking, ordered, path, issues } = props;
  const [uploading, setUploading] = useState('');
  const list = useRef<HTMLOListElement>(null);

  const replace = (id: string, change: Partial<Choice>, key?: string) =>
    onChange(
      choices.map((c) => (c.id === id ? { ...c, ...change } : c)),
      key,
    );

  const focusRow = (index: number) =>
    requestAnimationFrame(() =>
      list.current?.querySelectorAll<HTMLInputElement>('.option__text')[index]?.focus(),
    );

  const add = (at: number) => {
    const next = [...choices];
    next.splice(at, 0, newChoice());
    onChange(next);
    focusRow(at);
  };

  const attach = async (id: string, file: File | undefined) => {
    if (!file) return;
    setUploading(id);
    const image = await uploadImage(file);
    setUploading('');
    if (image) replace(id, { image });
  };

  const paste = (event: ClipboardEvent, index: number) => {
    const lines = pastedLines(event.clipboardData?.getData('text/plain') ?? '');
    if (!lines) return;
    event.preventDefault();
    const at = choices[index];
    if (!at) return;
    // An empty row takes the first line; a written one keeps its text.
    const [first = '', ...rest] = lines;
    const head = at.text.trim() ? [at, newChoice(first)] : [{ ...at, text: first }];
    const next = [...choices];
    next.splice(index, 1, ...head, ...rest.map((text) => newChoice(text)));
    onChange(next);
  };

  return (
    <>
      <ol class="options" ref={list}>
        {choices.map((choice, index) => {
          const letter = letterFor(index, prompt);
          const error =
            issueAt(issues, `${path}.${index}.text`) ?? issueAt(issues, `${path}.${index}`);
          const correct = marking?.correct.includes(choice.id) ?? false;
          const label = ordered
            ? t('editor.item', { n: index + 1 })
            : t('editor.option', { letter });
          return (
            <li
              key={choice.id}
              class="option"
              onPaste={(e) => {
                const file = firstImage(e.clipboardData?.files);
                if (!file) return;
                e.preventDefault();
                e.stopPropagation();
                attach(choice.id, file);
              }}
              onDragOver={(e) => e.preventDefault()}
              onDrop={(e) => {
                e.preventDefault();
                e.stopPropagation();
                attach(choice.id, firstImage(e.dataTransfer?.files));
              }}
            >
              {marking ? (
                // biome-ignore lint/a11y/useAriaPropsSupportedByRole: the role is always checkbox or radio.
                <button
                  type="button"
                  class="option__mark"
                  role={marking.several ? 'checkbox' : 'radio'}
                  aria-checked={correct}
                  aria-label={t('editor.markCorrect', { letter })}
                  onClick={() => marking.toggle(choice.id)}
                >
                  <Bubble state={correct ? 'filled' : 'empty'}>{letter}</Bubble>
                </button>
              ) : (
                <span class="option__mark">
                  <Bubble>{ordered ? index + 1 : letter}</Bubble>
                </span>
              )}
              <input
                class="input option__text"
                dir="auto"
                aria-label={label}
                aria-invalid={error ? true : undefined}
                value={choice.text}
                onInput={(e) =>
                  replace(choice.id, { text: e.currentTarget.value }, `text:${choice.id}`)
                }
                onPaste={(e) => {
                  if (!e.clipboardData?.files.length) paste(e, index);
                }}
                onKeyDown={(e) => {
                  if (e.key !== 'Enter' || e.ctrlKey || e.metaKey || e.isComposing) return;
                  e.preventDefault();
                  add(index + 1);
                }}
              />
              <div class="option__tools">
                {ordered && (
                  <>
                    <button
                      type="button"
                      class="btn btn--quiet btn--icon"
                      aria-label={t('editor.moveItemUp', { n: index + 1 })}
                      disabled={index === 0}
                      onClick={() => onChange(moveItem(choices, index, index - 1))}
                    >
                      <IconUp />
                    </button>
                    <button
                      type="button"
                      class="btn btn--quiet btn--icon"
                      aria-label={t('editor.moveItemDown', { n: index + 1 })}
                      disabled={index === choices.length - 1}
                      onClick={() => onChange(moveItem(choices, index, index + 1))}
                    >
                      <IconDown />
                    </button>
                  </>
                )}
                <label class="btn btn--quiet btn--icon file-button">
                  <IconImage />
                  <span class="sr-only">{t('image.addTo', { letter })}</span>
                  <input
                    type="file"
                    class="sr-only"
                    accept="image/*"
                    onChange={(e) => {
                      attach(choice.id, firstImage(e.currentTarget.files));
                      e.currentTarget.value = '';
                    }}
                  />
                </label>
                <button
                  type="button"
                  class="btn btn--quiet btn--icon"
                  aria-label={
                    ordered
                      ? t('editor.removeItem', { n: index + 1 })
                      : t('editor.removeOption', { letter })
                  }
                  disabled={choices.length <= props.least}
                  onClick={() => onChange(choices.filter((c) => c.id !== choice.id))}
                >
                  <IconClose />
                </button>
              </div>
              {(choice.image || uploading === choice.id || error) && (
                <div class="option__extra">
                  {uploading === choice.id && <span class="muted">{t('image.uploading')}</span>}
                  {choice.image && (
                    <ImageEntry
                      image={choice.image}
                      onChange={(image) => replace(choice.id, { image }, `alt:${choice.id}`)}
                    />
                  )}
                  {error && <span class="field-error">{error}</span>}
                </div>
              )}
            </li>
          );
        })}
      </ol>
      <button type="button" class="btn btn--quiet add" onClick={() => add(choices.length)}>
        <IconPlus />
        {ordered ? t('editor.addItem') : t('editor.addOption')}
      </button>
    </>
  );
}
