import type { ApiError } from '@shared/api/types/ApiError';
import type { ErrorCode } from '@shared/api/types/ErrorCode';
import type { JoinInfo } from '@shared/api/types/JoinInfo';
import type { JoinRequest } from '@shared/api/types/JoinRequest';
import type { JoinResponse } from '@shared/api/types/JoinResponse';
import type { MessageKey } from '../i18n';

const TIMEOUT_MS = 10_000;

export type Result<T> = { ok: true; value: T } | { ok: false; error: ErrorCode | 'network' };

async function request<T>(path: string, body?: unknown): Promise<Result<T>> {
  const abort = new AbortController();
  const timer = setTimeout(() => abort.abort(), TIMEOUT_MS);
  try {
    const response = await fetch(path, {
      method: body ? 'POST' : 'GET',
      headers: body ? { 'Content-Type': 'application/json', 'X-AirQuiz': '1' } : {},
      body: body ? JSON.stringify(body) : undefined,
      signal: abort.signal,
    });
    const json: unknown = await response.json();
    if (response.ok) return { ok: true, value: json as T };
    return { ok: false, error: (json as ApiError).code ?? 'internal' };
  } catch {
    return { ok: false, error: 'network' };
  } finally {
    clearTimeout(timer);
  }
}

export const lookUp = (code: string) => request<JoinInfo>(`/api/join/${code}`);
export const join = (code: string, body: JoinRequest) =>
  request<JoinResponse>(`/api/join/${code}`, body);

const MESSAGES: Partial<Record<ErrorCode | 'network', MessageKey>> = {
  not_found: 'error.notFound',
  session_full: 'error.full',
  session_locked: 'error.locked',
  session_ended: 'error.ended',
  name_taken: 'error.nameTaken',
  approval_denied: 'error.denied',
  too_many_attempts: 'error.tooMany',
  invalid: 'error.invalid',
  bad_request: 'error.invalid',
  network: 'error.network',
};

export const errorKey = (error: ErrorCode | 'network'): MessageKey =>
  MESSAGES[error] ?? 'error.network';
