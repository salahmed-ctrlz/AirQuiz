import { Field } from '@shared/ui/Field';
import { useState } from 'preact/hooks';
import { t } from '../../i18n';
import { Qr } from './Qr';
import { wifiQrText } from './wifi';

export function WifiCode({ network }: { network: string }) {
  const [name, setName] = useState(network);
  const [password, setPassword] = useState('');
  return (
    <details>
      <summary>{t('share.wifi')}</summary>
      <div class="stack">
        <Field label={t('share.wifiName')}>
          {(ids) => (
            <input
              {...ids}
              class="input"
              value={name}
              autocomplete="off"
              onInput={(e) => setName(e.currentTarget.value)}
            />
          )}
        </Field>
        <Field label={t('share.wifiPassword')} hint={t('share.wifiPasswordHint')}>
          {(ids) => (
            <input
              {...ids}
              class="input"
              dir="ltr"
              value={password}
              autocomplete="off"
              autocapitalize="off"
              spellcheck={false}
              onInput={(e) => setPassword(e.currentTarget.value)}
            />
          )}
        </Field>
        {name && (
          <figure class="wifi-code">
            <Qr
              data={wifiQrText(name, password)}
              label={t('share.wifiQrLabel', { network: name })}
            />
            <figcaption>{t('share.wifiStep', { network: name })}</figcaption>
          </figure>
        )}
      </div>
    </details>
  );
}
