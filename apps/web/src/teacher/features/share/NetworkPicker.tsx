import type { NetworkInterface } from '@shared/api/types/NetworkInterface';
import { useState } from 'preact/hooks';
import { errorText } from '../../app/errors';
import { refreshNetwork, share } from '../../app/network';
import { t } from '../../i18n';

const reason = (nic: NetworkInterface) =>
  nic.kind === 'vpn'
    ? t('share.why.vpn')
    : nic.kind === 'virtual'
      ? t('share.why.virtual')
      : t('share.why.other');

export function NetworkPicker({ interfaces }: { interfaces: NetworkInterface[] }) {
  const usable = interfaces
    .filter((nic) => nic.usable)
    .sort((a, b) => Number(b.recommended) - Number(a.recommended));
  const unusable = interfaces.filter((nic) => !nic.usable);
  const [picked, setPicked] = useState<string>();
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState<unknown>(null);
  // Falls back when the picked adapter disappears between refreshes.
  const chosen = usable.find((nic) => nic.id === picked) ?? usable[0];

  const start = async (event: Event) => {
    event.preventDefault();
    if (!chosen) return;
    setBusy(true);
    setError(null);
    try {
      await share(chosen.id);
    } catch (cause) {
      setError(cause);
      await refreshNetwork();
    }
    setBusy(false);
  };

  return (
    <form class="networks" onSubmit={start}>
      {chosen ? (
        <>
          <p>{t('share.intro')}</p>
          <fieldset>
            <legend class="sr-only">{t('share.networks')}</legend>
            {usable.map((nic) => (
              <label class="network" key={nic.id}>
                <input
                  type="radio"
                  name="network"
                  value={nic.id}
                  checked={nic.id === chosen.id}
                  onChange={() => setPicked(nic.id)}
                />
                <span class="network__name">{nic.label}</span>
                <span class="network__detail">
                  {t(`share.kind.${nic.kind}`)}
                  {nic.recommended && `, ${t('share.recommended')}`}
                </span>
              </label>
            ))}
          </fieldset>
        </>
      ) : (
        <p role="status">{t('share.none')}</p>
      )}
      {error !== null && (
        <p class="form-error" role="alert">
          {errorText(error)}
        </p>
      )}
      {chosen && (
        <button type="submit" class="btn btn--primary btn--wide btn--big" disabled={busy}>
          {busy ? t('share.sharing') : t('share.button', { network: chosen.label })}
        </button>
      )}
      {unusable.length > 0 && (
        <details>
          <summary>{t('share.other')}</summary>
          <ul class="unusable">
            {unusable.map((nic) => (
              <li key={nic.id}>
                <span class="network__name">{nic.label}</span>
                <span class="network__detail">{reason(nic)}</span>
              </li>
            ))}
          </ul>
        </details>
      )}
      <button type="button" class="btn btn--quiet networks__refresh" onClick={refreshNetwork}>
        {t('share.refresh')}
      </button>
    </form>
  );
}
