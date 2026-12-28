import { parseNumber } from '@shared/lib/text';
import { useState } from 'preact/hooks';

interface Props {
  id?: string;
  value: number;
  onCommit: (value: number) => void;
  'aria-describedby'?: string;
  'aria-invalid'?: boolean;
}

/**
 * A text box for numbers: accepts the comma or Arabic separator a teacher
 * types, and keeps a half-written "2." on screen instead of rewriting it.
 */
export function NumberInput({ value, onCommit, ...ids }: Props) {
  const [draft, setDraft] = useState<string | null>(null);
  return (
    <input
      {...ids}
      class="input input--short figures"
      inputMode="decimal"
      value={draft ?? String(value)}
      onInput={(e) => {
        const text = e.currentTarget.value;
        setDraft(text);
        const parsed = parseNumber(text);
        if (parsed !== null) onCommit(parsed);
      }}
      onBlur={() => setDraft(null)}
    />
  );
}
