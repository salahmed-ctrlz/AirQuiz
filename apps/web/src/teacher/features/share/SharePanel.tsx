import { confirm } from '@shared/ui/Confirm';
import { Dialog } from '@shared/ui/Dialog';
import type { SharingState } from '@shared/api/types/SharingState';
import { useEffect } from 'preact/hooks';
import { errorText } from '../../app/errors';
import {
  network,
  networkError,
  refreshNetwork,
  sharePanelOpen,
  shortAddress,
  stopSharing,
} from '../../app/network';
import { t } from '../../i18n';
import { toast } from '@shared/ui/Toast';
import { CopyButton } from './CopyButton';
import { NetworkPicker } from './NetworkPicker';
import { Qr } from './Qr';
import { WifiCode } from './WifiCode';
import './share.css';

const REFRESH_MS = 4000;

function Address({ url, friendly }: { url: string; friendly?: string | null }) {
  return (
    <section class="address">
      <h3>{t('share.address')}</h3>
      <p class="address__url figures">{shortAddress(url)}</p>
      {friendly && (
        <p class="address__also">{t('share.alsoAt', { url: shortAddress(friendly) })}</p>
      )}
      <Qr data={url} label={t('share.qrLabel', { url: shortAddress(url) })} class="address__qr" />
      <CopyButton text={url} label={t('share.copyAddress')} />
    </section>
  );
}

function Shared({ sharing }: { sharing: SharingState }) {
  const stop = async () => {
    const ok = await confirm({
      title: t('share.stopTitle'),
      body: t('share.stopBody', { network: sharing.label }),
      confirmLabel: t('share.stop'),
      cancelLabel: t('common.cancel'),
      closeLabel: t('common.close'),
      danger: true,
    });
    if (!ok) return;
    try {
      await stopSharing();
    } catch (error) {
      toast({ text: errorText(error), tone: 'error' });
    }
  };

  return (
    <div class="stack">
      <p>{t('share.on', { network: sharing.label })}</p>
      <Address url={sharing.url} friendly={sharing.friendly_url} />
      <p class="seen" role="status">
        {sharing.devices_seen > 0
          ? t('share.seen', { count: sharing.devices_seen })
          : t('share.seenNone')}
      </p>
      <details>
        <summary>{t('share.help')}</summary>
        <ol class="help">
          <li>
            <strong>{t('share.help.sameTitle')}</strong>
            <p>{t('share.help.same', { network: sharing.label })}</p>
          </li>
          <li>
            <strong>{t('share.help.firewallTitle')}</strong>
            <p>{t('share.help.firewall')}</p>
          </li>
          <li>
            <strong>{t('share.help.hotspotTitle')}</strong>
            <p>{t('share.help.hotspot')}</p>
          </li>
        </ol>
      </details>
      <WifiCode network={sharing.label} />
      <button type="button" class="btn btn--danger" onClick={stop}>
        {t('share.stop')}
      </button>
    </div>
  );
}

export function SharePanel() {
  // The device count and a lost network show up while the teacher is looking.
  useEffect(() => {
    refreshNetwork();
    const timer = setInterval(refreshNetwork, REFRESH_MS);
    return () => clearInterval(timer);
  }, []);

  const status = network.value;
  const close = () => {
    sharePanelOpen.value = false;
  };

  return (
    <Dialog title={t('share.title')} closeLabel={t('common.close')} onClose={close} variant="sheet">
      {!status ? (
        <p role="status">
          {networkError.value ? t('share.unreachable') : t('common.loading')}
        </p>
      ) : !status.can_share ? (
        <div class="stack">
          <p>{t('share.hostedIntro')}</p>
          <Address url={status.public_url ?? location.origin} />
        </div>
      ) : status.sharing && !status.lost ? (
        <Shared sharing={status.sharing} />
      ) : (
        <div class="stack">
          {status.lost && (
            <p class="form-error" role="alert">
              {t('share.lostBody', { network: status.sharing?.label ?? '' })}
            </p>
          )}
          <NetworkPicker interfaces={status.interfaces} />
        </div>
      )}
    </Dialog>
  );
}
