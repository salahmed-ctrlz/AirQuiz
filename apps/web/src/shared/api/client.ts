import type { ApiError } from './types/ApiError';
import type { AppSettings } from './types/AppSettings';
import type { AuthStatus } from './types/AuthStatus';
import type { ChangePasswordRequest } from './types/ChangePasswordRequest';
import type { CreateSessionRequest } from './types/CreateSessionRequest';
import type { CreateUserRequest } from './types/CreateUserRequest';
import type { ErrorCode } from './types/ErrorCode';
import type { GradeRequest } from './types/GradeRequest';
import type { ImageRef } from './types/ImageRef';
import type { ImportResult } from './types/ImportResult';
import type { Issue } from './types/Issue';
import type { LoginRequest } from './types/LoginRequest';
import type { NetworkStatus } from './types/NetworkStatus';
import type { ParticipantAction } from './types/ParticipantAction';
import type { Quiz } from './types/Quiz';
import type { QuizSummary } from './types/QuizSummary';
import type { Response as StoredResponse } from './types/Response';
import type { Session } from './types/Session';
import type { SessionAction } from './types/SessionAction';
import type { SessionDetail } from './types/SessionDetail';
import type { SessionListItem } from './types/SessionListItem';
import type { SessionReport } from './types/SessionReport';
import type { SessionSettings } from './types/SessionSettings';
import type { SetupRequest } from './types/SetupRequest';
import type { UpdateUserRequest } from './types/UpdateUserRequest';
import type { User } from './types/User';

export type QuizFormat = 'airquiz' | 'json' | 'csv' | 'gift' | 'aiken' | 'moodle';
export type SessionFormat = 'csv' | 'xlsx' | 'html';

/** `code` is the server's stable code, or `offline` when no answer came back at all. */
export class ApiFailure extends Error {
  constructor(
    readonly code: ErrorCode | 'offline',
    message: string,
    readonly status = 0,
    readonly issues: Issue[] = [],
  ) {
    super(message);
    this.name = 'ApiFailure';
  }
}

export type Transport = (input: string, init?: RequestInit) => Promise<Response>;

const TIMEOUT_MS = 20_000;
/** Imports, backups and restores move whole files. */
const SLOW_TIMEOUT_MS = 300_000;

interface Call {
  method?: 'GET' | 'POST' | 'PUT' | 'PATCH' | 'DELETE';
  body?: unknown;
  raw?: Blob;
  slow?: boolean;
  signal?: AbortSignal;
}

export function createClient(transport: Transport = (input, init) => fetch(input, init)) {
  async function send(path: string, call: Call = {}): Promise<Response> {
    const method = call.method ?? 'GET';
    const headers: Record<string, string> = {};
    // A cross-site form cannot set this header, which is what blocks forged requests.
    if (method !== 'GET') headers['X-AirQuiz'] = '1';
    let body: BodyInit | undefined;
    if (call.raw) {
      body = call.raw;
      headers['Content-Type'] = call.raw.type || 'application/octet-stream';
    } else if (call.body !== undefined) {
      body = JSON.stringify(call.body);
      headers['Content-Type'] = 'application/json';
    }
    // Older WebKit views have no AbortSignal.any, so the two reasons to stop are joined by hand.
    const stop = new AbortController();
    const timer = setTimeout(() => stop.abort(), call.slow ? SLOW_TIMEOUT_MS : TIMEOUT_MS);
    const abort = () => stop.abort();
    call.signal?.addEventListener('abort', abort, { once: true });

    let response: Response;
    try {
      response = await transport(path, {
        method,
        headers,
        body,
        credentials: 'same-origin',
        signal: stop.signal,
      });
    } catch (cause) {
      if (call.signal?.aborted) throw cause;
      throw new ApiFailure('offline', 'The server did not answer.');
    } finally {
      clearTimeout(timer);
      call.signal?.removeEventListener('abort', abort);
    }
    if (!response.ok) throw await failure(response);
    return response;
  }

  async function failure(response: Response): Promise<ApiFailure> {
    try {
      const error = (await response.json()) as ApiError;
      if (typeof error.code === 'string') {
        return new ApiFailure(error.code, error.message, response.status, error.issues ?? []);
      }
    } catch {
      // A proxy or a crash answered with something that is not our JSON.
    }
    return new ApiFailure('internal', response.statusText, response.status);
  }

  async function json<T>(path: string, call?: Call): Promise<T> {
    const response = await send(path, call);
    return (await response.json()) as T;
  }

  async function done(path: string, call?: Call): Promise<void> {
    await send(path, call);
  }

  const id = encodeURIComponent;

  return {
    authStatus: () => json<AuthStatus>('/api/auth/status'),
    signInLocal: () => json<User>('/api/auth/local', { method: 'POST' }),
    signIn: (body: LoginRequest) => json<User>('/api/auth/login', { method: 'POST', body }),
    setup: (body: SetupRequest) => json<User>('/api/auth/setup', { method: 'POST', body }),
    signOut: () => done('/api/auth/logout', { method: 'POST' }),
    changePassword: (body: ChangePasswordRequest) =>
      done('/api/auth/password', { method: 'POST', body }),

    users: () => json<User[]>('/api/users'),
    createUser: (body: CreateUserRequest) => json<User>('/api/users', { method: 'POST', body }),
    updateUser: (userId: string, body: Partial<UpdateUserRequest>) =>
      json<User>(`/api/users/${id(userId)}`, { method: 'PATCH', body }),
    deleteUser: (userId: string) => done(`/api/users/${id(userId)}`, { method: 'DELETE' }),

    quizzes: (query = '') => json<QuizSummary[]>(`/api/quizzes${query ? `?q=${id(query)}` : ''}`),
    quiz: (quizId: string) => json<Quiz>(`/api/quizzes/${id(quizId)}`),
    createQuiz: (quiz: Quiz) => json<Quiz>('/api/quizzes', { method: 'POST', body: quiz }),
    saveQuiz: (quiz: Quiz, signal?: AbortSignal) =>
      json<Quiz>(`/api/quizzes/${id(quiz.id)}`, { method: 'PUT', body: quiz, signal }),
    deleteQuiz: (quizId: string) => done(`/api/quizzes/${id(quizId)}`, { method: 'DELETE' }),
    duplicateQuiz: (quizId: string) =>
      json<Quiz>(`/api/quizzes/${id(quizId)}/duplicate`, { method: 'POST' }),
    importQuiz: (file: Blob, filename: string) =>
      json<ImportResult>(`/api/quizzes/import?filename=${id(filename)}`, {
        method: 'POST',
        raw: file,
        slow: true,
      }),
    quizExportUrl: (quizId: string, format: QuizFormat) =>
      `/api/quizzes/${id(quizId)}/export?format=${format}`,

    uploadImage: (image: Blob) =>
      json<ImageRef>('/api/media', { method: 'POST', raw: image, slow: true }),

    sessions: () => json<SessionListItem[]>('/api/sessions'),
    createSession: (body: CreateSessionRequest) =>
      json<Session>('/api/sessions', { method: 'POST', body }),
    session: (sessionId: string) => json<SessionDetail>(`/api/sessions/${id(sessionId)}`),
    deleteSession: (sessionId: string) =>
      done(`/api/sessions/${id(sessionId)}`, { method: 'DELETE' }),
    saveSessionSettings: (sessionId: string, settings: SessionSettings) =>
      json<Session>(`/api/sessions/${id(sessionId)}/settings`, {
        method: 'PATCH',
        body: settings,
      }),
    sessionAction: (sessionId: string, action: SessionAction) =>
      json<Session>(`/api/sessions/${id(sessionId)}/actions`, { method: 'POST', body: action }),
    participantAction: (sessionId: string, participantId: string, action: ParticipantAction) =>
      done(`/api/sessions/${id(sessionId)}/participants/${id(participantId)}/actions`, {
        method: 'POST',
        body: action,
      }),
    grade: (sessionId: string, body: GradeRequest) =>
      json<StoredResponse>(`/api/sessions/${id(sessionId)}/grades`, { method: 'PUT', body }),
    report: (sessionId: string) => json<SessionReport>(`/api/sessions/${id(sessionId)}/report`),
    sessionExportUrl: (sessionId: string, format: SessionFormat) =>
      `/api/sessions/${id(sessionId)}/export?format=${format}`,

    network: () => json<NetworkStatus>('/api/network'),
    share: (interfaceId: string) =>
      json<NetworkStatus>('/api/network/share', {
        method: 'POST',
        body: { interface_id: interfaceId },
      }),
    stopSharing: () => json<NetworkStatus>('/api/network/share', { method: 'DELETE' }),
    qrUrl: (data: string) => `/api/qr.svg?data=${id(data)}`,

    settings: () => json<AppSettings>('/api/settings'),
    saveSettings: (body: AppSettings) =>
      json<AppSettings>('/api/settings', { method: 'PUT', body }),
    backupUrl: '/api/backup',
    restore: (archive: Blob) => done('/api/restore', { method: 'POST', raw: archive, slow: true }),
    quit: () => done('/api/quit', { method: 'POST' }),
  };
}

export type Client = ReturnType<typeof createClient>;
