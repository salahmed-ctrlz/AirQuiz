import type { Session } from '@shared/api/types/Session';
import { joinAddress, joinLink, network, sharePanelOpen, shortAddress } from '../../app/network';
import { t } from '../../i18n';
import { Qr } from '../share/Qr';

/** How to get in: address, code and a QR that carries both. */
export function JoinSign({ session }: { session: Session }) {
  const address = joinAddress(network.value);
  return (
    <div class="join-sign">
      {address ? (
        <>
          <Qr
            data={joinLink(address, session.code)}
            label={t('run.qrLabel')}
            class="join-sign__qr"
          />
          <div>
            <p>{t('run.joinAt')}</p>
            <p class="join-sign__address figures">{shortAddress(address)}</p>
            <p class="muted">{t('run.code')}</p>
            <p class="join-sign__code figures">{session.code}</p>
          </div>
        </>
      ) : (
        <div>
          <p class="muted">{t('run.code')}</p>
          <p class="join-sign__code figures">{session.code}</p>
          <p class="form-error">{t('run.notShared')}</p>
          <button
            type="button"
            class="btn btn--primary"
            onClick={() => {
              sharePanelOpen.value = true;
            }}
          >
            {t('run.share')}
          </button>
        </div>
      )}
    </div>
  );
}
