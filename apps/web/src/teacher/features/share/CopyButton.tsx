import { toast } from '@shared/ui/Toast';
import { useState } from 'preact/hooks';
import { t } from '../../i18n';

export function CopyButton({ text, label }: { text: string; label: string }) {
  const [copied, setCopied] = useState(false);
  const copy = async () => {
    try {
      // Plain http on a LAN has no clipboard API; say so instead of failing silently.
      await navigator.clipboard.writeText(text);
      setCopied(true);
      setTimeout(() => setCopied(false), 2000);
    } catch {
      toast({ text: t('common.copyFailed'), tone: 'error' });
    }
  };
  return (
    <button type="button" class="btn" onClick={copy}>
      {copied ? t('common.copied') : label}
    </button>
  );
}
