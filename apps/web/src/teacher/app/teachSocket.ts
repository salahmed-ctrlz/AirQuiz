import { signal } from '@preact/signals';
import type { TeachClientMessage } from '@shared/api/types/TeachClientMessage';
import type { TeachServerMessage } from '@shared/api/types/TeachServerMessage';
import { createSocket, type LiveSocket, type SocketLike, socketUrl } from '@shared/lib/socket';
import { network } from './network';

export type TeachListener = (message: TeachServerMessage) => void;

export const teachOnline = signal(true);

let socket: LiveSocket<TeachClientMessage> | null = null;
let watching: string | null = null;
const listeners = new Set<TeachListener>();
let createOverride: ((url: string) => SocketLike) | undefined;

/** The development mock swaps the WebSocket here. */
export function useSocketFactory(create: (url: string) => SocketLike) {
  createOverride = create;
}

export function startTeachSocket(): () => void {
  socket = createSocket<TeachServerMessage, TeachClientMessage>({
    url: socketUrl('/ws/teach'),
    ping: { type: 'ping' },
    create: createOverride,
    // A fresh connection knows nothing, so the watched session is asked for again.
    onOpen: () => {
      teachOnline.value = true;
      if (watching) socket?.send({ type: 'watch', session_id: watching });
    },
    onStatus: (status) => {
      if (status === 'connecting') teachOnline.value = false;
    },
    onMessage: (message) => {
      if (message.type === 'network') network.value = message.status;
      for (const listener of listeners) listener(message);
    },
  });
  return () => {
    socket?.close();
    socket = null;
  };
}

export function watchSession(sessionId: string, listener: TeachListener): () => void {
  watching = sessionId;
  listeners.add(listener);
  socket?.send({ type: 'watch', session_id: sessionId });
  return () => {
    listeners.delete(listener);
    if (watching === sessionId && listeners.size === 0) {
      watching = null;
      socket?.send({ type: 'unwatch' });
    }
  };
}
