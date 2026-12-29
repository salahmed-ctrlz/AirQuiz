import { signal } from '@preact/signals';
import type { NetworkStatus } from '@shared/api/types/NetworkStatus';
import { api } from './api';

export const network = signal<NetworkStatus | null>(null);
export const networkError = signal<unknown>(null);
export const sharePanelOpen = signal(false);

export async function refreshNetwork() {
  try {
    network.value = await api.network();
    networkError.value = null;
  } catch (error) {
    networkError.value = error;
  }
}

export async function share(interfaceId: string) {
  network.value = await api.share(interfaceId);
}

export async function stopSharing() {
  network.value = await api.stopSharing();
}

/** Where students type the address, or `null` when they cannot connect yet. */
export function joinAddress(status: NetworkStatus | null): string | null {
  if (!status) return null;
  if (!status.can_share) return status.public_url ?? location.origin;
  return status.lost ? null : (status.sharing?.url ?? null);
}

/** `http://192.168.1.20/` reads better on a wall as `192.168.1.20`. */
export const shortAddress = (url: string) => url.replace(/^https?:\/\//, '').replace(/\/$/, '');

/** The student app reads the code from `/j/123456`. */
export const joinLink = (base: string, code: string) =>
  `${base.replace(/\/$/, '')}/j/${encodeURIComponent(code)}`;
