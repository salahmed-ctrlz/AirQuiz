/**
 * A WebSocket that survives classroom Wi-Fi: it reconnects with full-jitter
 * backoff, notices a dead link by pinging, and retries at once when the phone
 * wakes up or finds a network again.
 */

export interface SocketLike {
  send(data: string): void;
  close(): void;
  onopen: (() => void) | null;
  onmessage: ((event: { data: unknown }) => void) | null;
  onclose: (() => void) | null;
  onerror: (() => void) | null;
}

export type LinkStatus = 'connecting' | 'open' | 'closed';

export interface LiveSocketOptions<In, Out> {
  url: string;
  /** Sent on a timer; the server must answer it with any message. */
  ping: Out;
  /** Runs on every (re)connection, before anything else is sent. */
  onOpen(): void;
  onMessage(message: In): void;
  onStatus?(status: LinkStatus): void;
  create?: (url: string) => SocketLike;
  random?: () => number;
}

export interface LiveSocket<Out> {
  /** False when the message was not handed to an open connection. */
  send(message: Out): boolean;
  /** Skip the backoff wait and connect now; on an open link, check it is alive. */
  wake(): void;
  close(): void;
}

export const PING_EVERY_MS = 15_000;
export const REPLY_TIMEOUT_MS = 10_000;
export const CONNECT_TIMEOUT_MS = 10_000;
const BACKOFF_BASE_MS = 500;
const BACKOFF_MAX_MS = 8_000;

export function backoffDelay(attempt: number, random: number): number {
  return random * Math.min(BACKOFF_MAX_MS, BACKOFF_BASE_MS * 2 ** attempt);
}

export function socketUrl(path: string, location: Location = window.location): string {
  return `${location.protocol === 'https:' ? 'wss' : 'ws'}://${location.host}${path}`;
}

export function createSocket<In, Out>(options: LiveSocketOptions<In, Out>): LiveSocket<Out> {
  const create = options.create ?? ((url) => new WebSocket(url) as unknown as SocketLike);
  const random = options.random ?? Math.random;
  let socket: SocketLike | null = null;
  let isOpen = false;
  let stopped = false;
  let attempt = 0;
  let retryTimer: ReturnType<typeof setTimeout> | undefined;
  let replyTimer: ReturnType<typeof setTimeout> | undefined;
  let pingTimer: ReturnType<typeof setInterval> | undefined;

  function detach() {
    clearTimeout(retryTimer);
    clearTimeout(replyTimer);
    clearInterval(pingTimer);
    replyTimer = undefined;
    isOpen = false;
    if (!socket) return;
    const old = socket;
    socket = null;
    old.onopen = old.onmessage = old.onclose = old.onerror = null;
    old.close();
  }

  // A dead link can take minutes to report `close`, so never wait for it.
  function retry() {
    detach();
    if (stopped) return;
    options.onStatus?.('connecting');
    retryTimer = setTimeout(connect, backoffDelay(attempt, random()));
    attempt += 1;
  }

  function expectReply(within: number) {
    if (replyTimer === undefined) replyTimer = setTimeout(retry, within);
  }

  function ping() {
    if (send(options.ping)) expectReply(REPLY_TIMEOUT_MS);
  }

  function connect() {
    if (stopped) return;
    options.onStatus?.('connecting');
    try {
      socket = create(options.url);
    } catch {
      retry();
      return;
    }
    expectReply(CONNECT_TIMEOUT_MS);
    socket.onopen = () => {
      clearTimeout(replyTimer);
      replyTimer = undefined;
      isOpen = true;
      pingTimer = setInterval(ping, PING_EVERY_MS);
      options.onStatus?.('open');
      options.onOpen();
    };
    socket.onmessage = (event) => {
      let message: In;
      try {
        message = JSON.parse(String(event.data)) as In;
      } catch {
        return;
      }
      // Only a message proves the link works; an open socket alone does not.
      attempt = 0;
      clearTimeout(replyTimer);
      replyTimer = undefined;
      options.onMessage(message);
    };
    socket.onclose = retry;
    socket.onerror = retry;
  }

  function send(message: Out): boolean {
    if (!socket || !isOpen) return false;
    try {
      socket.send(JSON.stringify(message));
      return true;
    } catch {
      return false;
    }
  }

  function wake() {
    if (stopped) return;
    if (isOpen) {
      clearTimeout(replyTimer);
      replyTimer = undefined;
      ping();
    } else {
      attempt = 0;
      detach();
      connect();
    }
  }

  function onVisibility() {
    if (document.visibilityState === 'visible') wake();
  }

  function close() {
    stopped = true;
    detach();
    window.removeEventListener('online', wake);
    document.removeEventListener('visibilitychange', onVisibility);
    options.onStatus?.('closed');
  }

  window.addEventListener('online', wake);
  document.addEventListener('visibilitychange', onVisibility);
  connect();

  return { send, wake, close };
}
