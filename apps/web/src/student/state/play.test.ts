import type { PlayClientMessage } from '@shared/api/types/PlayClientMessage';
import type { PlayServerMessage } from '@shared/api/types/PlayServerMessage';
import type { PlayState } from '@shared/api/types/PlayState';
import type { SocketLike } from '@shared/lib/socket';
import { afterEach, beforeEach, describe, expect, it, vi } from 'vitest';
import { createPlay, type Play } from './play';

class Server implements SocketLike {
  static all: Server[] = [];
  received: PlayClientMessage[] = [];
  onopen: SocketLike['onopen'] = null;
  onmessage: SocketLike['onmessage'] = null;
  onclose: SocketLike['onclose'] = null;
  onerror: SocketLike['onerror'] = null;
  constructor() {
    Server.all.push(this);
  }
  send(data: string) {
    this.received.push(JSON.parse(data));
  }
  close() {}
  say(message: PlayServerMessage) {
    this.onmessage?.({ data: JSON.stringify(message) });
  }
  welcome(extra: Partial<PlayState> = {}, answers = {}) {
    this.onopen?.();
    this.say({
      type: 'welcome',
      participant_id: 'p',
      name: 'Lina',
      state: { ...STATE, ...extra },
      answers,
      server_time: Date.now(),
    });
  }
  of<T extends PlayClientMessage['type']>(type: T) {
    return this.received.filter(
      (m): m is Extract<PlayClientMessage, { type: T }> => m.type === type,
    );
  }
}

const STATE: PlayState = {
  title: 'Quiz',
  organisation: '',
  code: '123456',
  mode: 'exam',
  status: 'running',
  ends_at: null,
  paused_remaining_ms: null,
  allow_back: true,
  track_focus: true,
  released: false,
  submitted: false,
};

const identity = { code: '123456', participantId: 'p', token: 'secret' };
const choice = (id: string) => ({ type: 'choice' as const, id });
const server = () => Server.all[Server.all.length - 1] as Server;
const open: Play[] = [];

function start(onGone = vi.fn()) {
  const play = createPlay(identity, { create: () => new Server(), onGone });
  open.push(play);
  return { play, onGone };
}

function reconnect() {
  server().onclose?.();
  vi.advanceTimersByTime(8_000);
}

function ack(index = -1) {
  const sent = server().of('answer').at(index);
  if (sent) server().say({ type: 'ack', question_id: sent.question_id, seq: sent.seq });
}

beforeEach(() => {
  vi.useFakeTimers();
  Server.all = [];
});
afterEach(() => {
  for (const play of open.splice(0)) play.close();
  vi.useRealTimers();
  localStorage.clear();
});

describe('play', () => {
  it('says hello with the token', () => {
    start();
    server().onopen?.();
    expect(server().received[0]).toEqual({ type: 'hello', token: 'secret' });
  });

  it('shows an answer at once and keeps it until acknowledged', () => {
    const { play } = start();
    server().welcome();
    play.answer('q1', choice('a'));
    expect(play.answers.value.q1).toEqual(choice('a'));
    expect(play.unsent.value).toBe(1);
    ack();
    expect(play.unsent.value).toBe(0);
  });

  it('resends what was answered offline, over the server copy', () => {
    const { play } = start();
    server().welcome();
    server().onclose?.();
    play.answer('q1', choice('b'));
    expect(play.unsent.value).toBe(1);
    vi.advanceTimersByTime(8_000);
    server().welcome({}, { q1: choice('a') });
    expect(play.answers.value.q1).toEqual(choice('b'));
    expect(server().of('answer')).toMatchObject([{ answer: choice('b') }]);
  });

  it('keeps unsent answers across a page reload', () => {
    const first = start().play;
    server().welcome();
    server().onclose?.();
    first.answer('q1', choice('a'));
    first.close();
    const second = start().play;
    server().welcome();
    expect(second.answers.value.q1).toEqual(choice('a'));
    expect(server().of('answer')).toHaveLength(1);
  });

  it('holds typed text until the student pauses, or flushes', () => {
    const { play } = start();
    server().welcome();
    play.answer('q1', { type: 'text', value: 'Ca' }, true);
    play.answer('q1', { type: 'text', value: 'Can' }, true);
    expect(server().of('answer')).toHaveLength(0);
    vi.advanceTimersByTime(400);
    expect(server().of('answer')).toMatchObject([{ answer: { value: 'Can' } }]);
    play.answer('q1', { type: 'text', value: 'Canberra' }, true);
    play.flush();
    expect(server().of('answer').at(-1)).toMatchObject({ answer: { value: 'Canberra' } });
  });

  it('submits only after every answer is acknowledged', () => {
    const { play } = start();
    server().welcome();
    play.answer('q1', choice('a'));
    play.answer('q2', { type: 'text', value: 'x' }, true);
    play.submit();
    expect(server().of('answer')).toHaveLength(2);
    expect(server().of('submit')).toHaveLength(0);
    ack(0);
    expect(server().of('submit')).toHaveLength(0);
    ack(1);
    expect(server().of('submit')).toHaveLength(1);
    expect(play.submitting.value).toBe(true);
    server().say({ type: 'state', state: { ...STATE, submitted: true }, server_time: Date.now() });
    expect(play.submitting.value).toBe(false);
  });

  it('finishes a submit that was pressed offline, even after a reload', () => {
    const first = start().play;
    server().welcome();
    server().onclose?.();
    first.submit();
    first.close();
    const second = start().play;
    expect(second.submitting.value).toBe(true);
    server().welcome();
    expect(server().of('submit')).toHaveLength(1);
  });

  it('repeats a submit that got no reply', () => {
    const { play } = start();
    server().welcome();
    play.submit();
    vi.advanceTimersByTime(5_000);
    expect(server().of('submit').length).toBeGreaterThan(1);
  });

  it('resends an answer the server never confirmed', () => {
    const { play } = start();
    server().welcome();
    play.answer('q1', choice('a'));
    vi.advanceTimersByTime(5_000);
    expect(server().of('answer')).toHaveLength(2);
  });

  it('reverts a refused answer and says which one', () => {
    const { play } = start();
    server().welcome({}, { q1: choice('a') });
    play.answer('q1', choice('b'));
    const sent = server().of('answer')[0];
    server().say({ type: 'reject', question_id: 'q1', seq: sent?.seq ?? 0, reason: 'closed' });
    expect(play.answers.value.q1).toEqual(choice('a'));
    expect(play.rejection.value).toEqual({ questionId: 'q1', reason: 'closed' });
    expect(play.unsent.value).toBe(0);
  });

  it('reports time away, after reconnecting if need be', () => {
    const { play } = start();
    server().welcome();
    reconnect();
    play.reportAway(4_000);
    play.reportAway(1_000);
    server().welcome();
    expect(server().of('focus')).toEqual([{ type: 'focus', away_ms: 5_000 }]);
  });

  it('stops when opened elsewhere, keeping its place', () => {
    const { play, onGone } = start();
    server().welcome();
    server().onclose?.();
    play.answer('q1', choice('a'));
    vi.advanceTimersByTime(8_000);
    server().say({ type: 'bye', reason: 'replaced' });
    expect(play.bye.value).toBe('replaced');
    expect(onGone).not.toHaveBeenCalled();
    vi.advanceTimersByTime(60_000);
    expect(Server.all).toHaveLength(2);
    expect(localStorage.getItem('airquiz.outbox.p')).not.toBeNull();
  });

  it('forgets everything when the token is unknown', () => {
    const { play, onGone } = start();
    server().welcome();
    play.answer('q1', choice('a'));
    server().say({ type: 'bye', reason: 'unknown_token' });
    expect(onGone).toHaveBeenCalledWith('unknown_token');
    expect(localStorage.getItem('airquiz.outbox.p')).toBeNull();
  });
});
