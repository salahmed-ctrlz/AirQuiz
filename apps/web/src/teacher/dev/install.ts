import type { SocketLike } from '@shared/lib/socket';
import { setMediaResolver } from '@shared/ui/Picture';
import { useTransport } from '../app/api';
import { useSocketFactory } from '../app/teachSocket';
import { handle, Refusal } from './server';
import { type Options, World } from './world';

/** `?mock&people=300&questions=60&shared` and friends. Development only. */
function readOptions(): Options {
  const query = new URLSearchParams(location.search);
  const saved = sessionStorage.getItem('airquiz.mock');
  // Flags survive navigation, which only keeps `?mock`.
  const source = [...query.keys()].length > 1 ? query : new URLSearchParams(saved ?? '');
  if (source === query) sessionStorage.setItem('airquiz.mock', query.toString());
  return {
    people: Number(source.get('people') ?? 31),
    questions: Number(source.get('questions') ?? 0),
    empty: source.has('empty'),
    hosted: source.has('hosted'),
    offline: source.has('offline'),
    setup: source.has('setup'),
    signedOut: source.has('signedout'),
    shared: source.has('shared'),
  };
}

export function install() {
  const world = new World(readOptions());
  setMediaResolver((id) => world.images.get(id) ?? `/media/${id}`);

  useTransport(async (input, init) => {
    const url = new URL(input, location.origin);
    const method = init?.method ?? 'GET';
    const body = typeof init?.body === 'string' ? JSON.parse(init.body) : init?.body;
    try {
      const result = await handle(world, method, url, body);
      if (result === undefined) return new Response(null, { status: 204 });
      return Response.json(result);
    } catch (error) {
      if (!(error instanceof Refusal)) throw error;
      const { code, issues, status } = error;
      return Response.json({ code, message: code, issues }, { status });
    }
  });

  useSocketFactory(() => {
    const socket: SocketLike = {
      onopen: null,
      onmessage: null,
      onclose: null,
      onerror: null,
      send(data) {
        const message = JSON.parse(data) as { type: string; session_id?: string };
        if (message.type === 'ping') world.broadcast({ type: 'pong', server_time: Date.now() });
        if (message.type === 'unwatch') world.watched = null;
        if (message.type !== 'watch') return;
        world.watched = message.session_id ?? null;
        const mock = world.sessions.get(world.watched ?? '');
        if (!mock) return world.broadcast({ type: 'gone' });
        world.broadcast({
          type: 'snapshot',
          detail: structuredClone({
            session: mock.session,
            questions: mock.questions,
            rows: mock.rows,
            rejoin_requests: world.rejoins.get(mock.session.id) ?? [],
          }),
          server_time: Date.now(),
        });
        world.sendLive(mock);
      },
      close() {
        clearInterval(timer);
      },
    };
    world.broadcast = (message) => {
      queueMicrotask(() => socket.onmessage?.({ data: JSON.stringify(message) }));
    };
    const timer = setInterval(() => world.tick(), 500);
    setTimeout(() => socket.onopen?.(), 30);
    return socket;
  });
}
