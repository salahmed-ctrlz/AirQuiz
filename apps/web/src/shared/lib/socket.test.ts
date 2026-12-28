import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import {
  backoffDelay,
  CONNECT_TIMEOUT_MS,
  createSocket,
  type LinkStatus,
  PING_EVERY_MS,
  REPLY_TIMEOUT_MS,
  type SocketLike,
  socketUrl,
} from './socket';

class Fake implements SocketLike {
  static all: Fake[] = [];
  sent: string[] = [];
  closed = false;
  onopen: SocketLike['onopen'] = null;
  onmessage: SocketLike['onmessage'] = null;
  onclose: SocketLike['onclose'] = null;
  onerror: SocketLike['onerror'] = null;
  constructor() {
    Fake.all.push(this);
  }
  send(data: string) {
    this.sent.push(data);
  }
  close() {
    this.closed = true;
  }
  receive(message: unknown) {
    this.onmessage?.({ data: JSON.stringify(message) });
  }
}

const last = () => Fake.all[Fake.all.length - 1] as Fake;

function start() {
  const messages: unknown[] = [];
  const statuses: LinkStatus[] = [];
  const onOpen = vi.fn();
  const socket = createSocket<unknown, unknown>({
    url: 'ws://quiz/ws/play',
    ping: { type: 'ping' },
    create: () => new Fake(),
    random: () => 1,
    onOpen,
    onMessage: (m) => messages.push(m),
    onStatus: (s) => statuses.push(s),
  });
  return { socket, messages, statuses, onOpen };
}

describe('socket', () => {
  beforeEach(() => {
    vi.useFakeTimers();
    Fake.all = [];
  });
  afterEach(() => vi.useRealTimers());

  it('backs off with full jitter up to eight seconds', () => {
    expect(backoffDelay(0, 1)).toBe(500);
    expect(backoffDelay(2, 1)).toBe(2000);
    expect(backoffDelay(10, 1)).toBe(8000);
    expect(backoffDelay(10, 0.25)).toBe(2000);
    expect(backoffDelay(3, 0)).toBe(0);
  });

  it('matches the page protocol', () => {
    const at = (protocol: string) => ({ protocol, host: '192.168.1.5:8000' }) as Location;
    expect(socketUrl('/ws/play', at('http:'))).toBe('ws://192.168.1.5:8000/ws/play');
    expect(socketUrl('/ws/play', at('https:'))).toBe('wss://192.168.1.5:8000/ws/play');
  });

  it('sends only while open', () => {
    const { socket, onOpen } = start();
    expect(socket.send({ a: 1 })).toBe(false);
    last().onopen?.();
    expect(onOpen).toHaveBeenCalledOnce();
    expect(socket.send({ a: 1 })).toBe(true);
    expect(last().sent).toEqual(['{"a":1}']);
    socket.close();
  });

  it('passes parsed messages on and ignores rubbish', () => {
    const { socket, messages } = start();
    last().onopen?.();
    last().onmessage?.({ data: '{not json' });
    last().receive({ type: 'pong' });
    expect(messages).toEqual([{ type: 'pong' }]);
    socket.close();
  });

  it('reconnects after a close, waiting longer each time', () => {
    const { socket, statuses } = start();
    last().onclose?.();
    expect(statuses.at(-1)).toBe('connecting');
    vi.advanceTimersByTime(499);
    expect(Fake.all).toHaveLength(1);
    vi.advanceTimersByTime(1);
    expect(Fake.all).toHaveLength(2);
    last().onerror?.();
    vi.advanceTimersByTime(999);
    expect(Fake.all).toHaveLength(2);
    vi.advanceTimersByTime(1);
    expect(Fake.all).toHaveLength(3);
    socket.close();
  });

  it('starts the backoff over once the server has spoken', () => {
    const { socket } = start();
    last().onclose?.();
    vi.advanceTimersByTime(500);
    last().onopen?.();
    last().receive({});
    last().onclose?.();
    vi.advanceTimersByTime(500);
    expect(Fake.all).toHaveLength(3);
    socket.close();
  });

  it('gives up on a connection that never opens', () => {
    const { socket } = start();
    vi.advanceTimersByTime(CONNECT_TIMEOUT_MS);
    expect(Fake.all[0]?.closed).toBe(true);
    vi.advanceTimersByTime(500);
    expect(Fake.all).toHaveLength(2);
    socket.close();
  });

  it('pings, and drops a link that stops answering', () => {
    const { socket } = start();
    last().onopen?.();
    vi.advanceTimersByTime(PING_EVERY_MS);
    expect(last().sent).toEqual(['{"type":"ping"}']);
    last().receive({ type: 'pong' });
    vi.advanceTimersByTime(PING_EVERY_MS);
    vi.advanceTimersByTime(REPLY_TIMEOUT_MS);
    expect(Fake.all[0]?.closed).toBe(true);
    socket.close();
  });

  it('connects at once when the network returns', () => {
    const { socket } = start();
    last().onclose?.();
    window.dispatchEvent(new Event('online'));
    expect(Fake.all).toHaveLength(2);
    vi.advanceTimersByTime(CONNECT_TIMEOUT_MS - 1);
    expect(Fake.all).toHaveLength(2);
    socket.close();
  });

  it('checks the link when the phone wakes', () => {
    const { socket } = start();
    last().onopen?.();
    document.dispatchEvent(new Event('visibilitychange'));
    expect(last().sent).toEqual(['{"type":"ping"}']);
    vi.advanceTimersByTime(REPLY_TIMEOUT_MS);
    expect(Fake.all[0]?.closed).toBe(true);
    socket.close();
  });

  it('stays closed once closed', () => {
    const { socket, statuses } = start();
    socket.close();
    window.dispatchEvent(new Event('online'));
    vi.advanceTimersByTime(60_000);
    expect(Fake.all).toHaveLength(1);
    expect(statuses.at(-1)).toBe('closed');
  });
});
