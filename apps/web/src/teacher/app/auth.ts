import { signal } from '@preact/signals';
import type { AuthStatus } from '@shared/api/types/AuthStatus';
import type { User } from '@shared/api/types/User';
import { api } from './api';

export const auth = signal<AuthStatus | null>(null);
export const authError = signal<unknown>(null);

export async function loadAuth() {
  authError.value = null;
  try {
    const status = await api.authStatus();
    // On the host computer the owner never types a password.
    if (!status.user && status.can_use_local && !status.needs_setup) {
      status.user = await api.signInLocal();
    }
    auth.value = status;
  } catch (error) {
    authError.value = error;
  }
}

export function signedIn(user: User) {
  if (auth.value) auth.value = { ...auth.value, user, needs_setup: false };
}

export async function signOut() {
  await api.signOut();
  if (auth.value) auth.value = { ...auth.value, user: null, can_use_local: false };
}
