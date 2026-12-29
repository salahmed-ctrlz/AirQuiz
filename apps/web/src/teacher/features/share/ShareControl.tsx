import { network, sharePanelOpen, shortAddress } from '../../app/network';
import { t } from '../../i18n';

/** Always on screen: where students can connect right now. */
export function ShareControl() {
  const status = network.value;
  if (!status) return null;

  const sharing = status.sharing;
  let state: 'on' | 'off' | 'lost' = 'off';
  let title = t('share.off');
  let address = '';
  if (!status.can_share) {
    state = 'on';
    title = t('share.online');
    address = shortAddress(status.public_url ?? location.origin);
  } else if (status.lost) {
    state = 'lost';
    title = t('share.lost');
  } else if (sharing) {
    state = 'on';
    title = t('share.on', { network: sharing.label });
    address = shortAddress(sharing.url);
  }

  return (
    <button
      type="button"
      class="share-control"
      data-state={state}
      aria-haspopup="dialog"
      onClick={() => {
        sharePanelOpen.value = true;
      }}
    >
      <span class="share-control__lamp" aria-hidden="true" />
      <span class="share-control__title">{title}</span>
      {address && <span class="share-control__address figures">{address}</span>}
    </button>
  );
}
