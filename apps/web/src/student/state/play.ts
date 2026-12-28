import { batch, signal } from '@preact/signals';
import type { Answer } from '@shared/api/types/Answer';
import type { ByeReason } from '@shared/api/types/ByeReason';
import type { LiveQuestionView } from '@shared/api/types/LiveQuestionView';
import type { PaperQuestion } from '@shared/api/types/PaperQuestion';
import type { ParticipantResult } from '@shared/api/types/ParticipantResult';
import type { PlayClientMessage } from '@shared/api/types/PlayClientMessage';
import type { PlayServerMessage } from '@shared/api/types/PlayServerMessage';
import type { PlayState } from '@shared/api/types/PlayState';
import type { RejectReason } from '@shared/api/types/RejectReason';
import { createClock } from '@shared/lib/clock';
import {
  createSocket,
  type LinkStatus,
  type LiveSocketOptions,
  socketUrl,
} from '@shared/lib/socket';
import type { Identity } from './identity';
import { createOutbox, type Entry } from './outbox';

export interface Rejection {
  questionId: string;
  reason: RejectReason;
}

const TYPING_PAUSE_MS = 400;
const RESEND_AFTER_MS = 5_000;

export interface PlayOptions {
  create?: LiveSocketOptions<unknown, unknown>['create'];
  /** Called once when this device's token stops being valid. */
  onGone?(reason: ByeReason): void;
}

/** One participant's connection: what the server said and what is still unsent. */
export function createPlay(identity: Identity, options: PlayOptions = {}) {
  const clock = createClock();
  const outbox = createOutbox(identity.participantId, clock.now);

  const link = signal<LinkStatus>('connecting');
  /** True after the first welcome; the screen then survives any disconnection. */
  const joined = signal(false);
  const pending = signal(false);
  const name = signal('');
  const state = signal<PlayState | null>(null);
  const paper = signal<PaperQuestion[] | null>(null);
  const answers = signal<Record<string, Answer>>({});
  const live = signal<LiveQuestionView | null>(null);
  const results = signal<ParticipantResult | null>(null);
  const bye = signal<ByeReason | null>(null);
  const unsent = signal(outbox.size());
  const rejection = signal<Rejection | null>(null);
  const submitting = signal(outbox.submitting);

  /** What the server holds, to fall back to when it refuses a change. */
  let confirmed: Record<string, Answer> = {};
  let ready = false;
  let helloAt = 0;
  let pingAt: number | null = null;
  let awayMs = 0;
  let submitSentAt = 0;
  const typing = new Map<string, ReturnType<typeof setTimeout>>();
  const sentAt = new Map<string, number>();

  const socket = createSocket<PlayServerMessage, PlayClientMessage>({
    url: socketUrl('/ws/play'),
    ping: { type: 'ping' },
    create: options.create,
    onOpen() {
      helloAt = Date.now();
      socket.send({ type: 'hello', token: identity.token });
    },
    onStatus(status) {
      link.value = status;
      if (status !== 'open') {
        ready = false;
        sentAt.clear();
        submitSentAt = 0;
      }
    },
    onMessage: receive,
  });

  // Catches anything the server never confirmed, including a lost submit.
  const sweep = setInterval(() => {
    for (const entry of outbox.entries()) {
      const last = sentAt.get(entry.questionId);
      if (last !== undefined && Date.now() - last >= RESEND_AFTER_MS) deliver(entry);
    }
    trySubmit();
  }, RESEND_AFTER_MS);

  function deliver(entry: Entry) {
    if (!ready || typing.has(entry.questionId)) return;
    const message: PlayClientMessage = {
      type: 'answer',
      question_id: entry.questionId,
      answer: entry.answer,
      seq: entry.seq,
    };
    if (socket.send(message)) sentAt.set(entry.questionId, Date.now());
  }

  function flush() {
    for (const [questionId, timer] of typing) {
      clearTimeout(timer);
      typing.delete(questionId);
      const entry = outbox.get(questionId);
      if (entry) deliver(entry);
    }
    trySubmit();
  }

  function trySubmit() {
    if (!ready || !submitting.value || outbox.size() > 0) return;
    if (Date.now() - submitSentAt < RESEND_AFTER_MS) return;
    if (socket.send({ type: 'submit' })) submitSentAt = Date.now();
  }

  function setSubmitting(value: boolean) {
    outbox.submitting = value;
    submitting.value = value;
    if (!value) submitSentAt = 0;
  }

  function show(questionId: string, answer: Answer | null) {
    const next = { ...answers.value };
    if (answer) next[questionId] = answer;
    else delete next[questionId];
    answers.value = next;
  }

  function sendAway() {
    if (!ready || awayMs === 0) return;
    if (socket.send({ type: 'focus', away_ms: awayMs })) awayMs = 0;
  }

  function applyState(next: PlayState) {
    state.value = next;
    if (!next.released) results.value = null;
    if (next.submitted) setSubmitting(false);
  }

  function receive(message: PlayServerMessage) {
    batch(() => handle(message));
  }

  function handle(message: PlayServerMessage) {
    switch (message.type) {
      case 'welcome': {
        clock.sample(message.server_time, helloAt);
        ready = true;
        joined.value = true;
        pending.value = false;
        name.value = message.name;
        confirmed = { ...message.answers };
        answers.value = confirmed;
        for (const entry of outbox.entries()) show(entry.questionId, entry.answer);
        applyState(message.state);
        for (const entry of outbox.entries()) deliver(entry);
        sendAway();
        trySubmit();
        pingAt = Date.now();
        socket.send({ type: 'ping' });
        break;
      }
      case 'pending':
        pending.value = true;
        break;
      case 'paper':
        paper.value = message.questions;
        break;
      case 'state':
        clock.sample(message.server_time);
        applyState(message.state);
        break;
      case 'live':
        clock.sample(message.server_time);
        live.value = message.view;
        break;
      case 'ack': {
        const entry = outbox.get(message.question_id);
        if (!entry || !outbox.settle(message.question_id, message.seq)) break;
        sentAt.delete(message.question_id);
        if (entry.answer) confirmed[message.question_id] = entry.answer;
        else delete confirmed[message.question_id];
        unsent.value = outbox.size();
        trySubmit();
        break;
      }
      case 'reject': {
        if (!outbox.settle(message.question_id, message.seq)) break;
        sentAt.delete(message.question_id);
        show(message.question_id, confirmed[message.question_id] ?? null);
        rejection.value = { questionId: message.question_id, reason: message.reason };
        unsent.value = outbox.size();
        trySubmit();
        break;
      }
      case 'results':
        results.value = message.result;
        break;
      case 'bye':
        bye.value = message.reason;
        close();
        // A replaced device keeps its place: the student may take it back.
        if (message.reason !== 'replaced') {
          outbox.destroy();
          options.onGone?.(message.reason);
        }
        break;
      case 'pong':
        clock.sample(message.server_time, pingAt ?? undefined);
        pingAt = null;
        break;
    }
  }

  function close() {
    clearInterval(sweep);
    for (const timer of typing.values()) clearTimeout(timer);
    typing.clear();
    ready = false;
    socket.close();
  }

  return {
    identity,
    clock,
    link,
    joined,
    pending,
    name,
    state,
    paper,
    answers,
    live,
    results,
    bye,
    unsent,
    rejection,
    submitting,

    /** `typed` holds the message back until the student pauses; it is stored at once. */
    answer(questionId: string, value: Answer | null, typed = false) {
      const entry = outbox.put(questionId, value);
      sentAt.delete(questionId);
      clearTimeout(typing.get(questionId));
      typing.delete(questionId);
      batch(() => {
        show(questionId, value);
        unsent.value = outbox.size();
      });
      if (!typed) {
        deliver(entry);
        return;
      }
      typing.set(
        questionId,
        setTimeout(() => {
          typing.delete(questionId);
          deliver(entry);
        }, TYPING_PAUSE_MS),
      );
    },
    flush,
    /** Sends everything outstanding first, then submits. Survives a reload. */
    submit() {
      setSubmitting(true);
      flush();
    },
    cancelSubmit: () => setSubmitting(false),
    reportAway(ms: number) {
      awayMs += Math.round(ms);
      sendAway();
    },
    reconnect: () => socket.wake(),
    close,
  };
}

export type Play = ReturnType<typeof createPlay>;
