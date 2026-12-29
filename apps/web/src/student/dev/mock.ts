/**
 * An in-memory stand-in for the server, for work and screenshots without one.
 * Loaded only in development, with `?mock=<scenario>`; `&lang=` and `&q=` help.
 */

import type { Answer } from '@shared/api/types/Answer';
import type { JoinInfo } from '@shared/api/types/JoinInfo';
import type { LivePhase } from '@shared/api/types/LivePhase';
import type { PlayClientMessage } from '@shared/api/types/PlayClientMessage';
import type { PlayServerMessage } from '@shared/api/types/PlayServerMessage';
import type { PlayState } from '@shared/api/types/PlayState';
import type { SocketLike } from '@shared/lib/socket';
import { setMediaResolver } from '@shared/ui/Picture';
import { PAPER, RESULT_ITEMS } from './paper';
import { PICTURES } from './pictures';

export const SCENARIOS = [
  'join',
  'details',
  'full',
  'pending',
  'lobby',
  'exam',
  'noback',
  'paused',
  'lastminute',
  'offline',
  'submitted',
  'over',
  'results',
  'live',
  'reveal',
  'board',
  'removed',
  'replaced',
] as const;

const TITLE = 'Term 2 review';
const ORGANISATION = 'Riverside Secondary School';

const ANSWERS: Record<string, Answer> = {
  q1: { type: 'choice', id: 'b' },
  q2: { type: 'choices', ids: ['a', 'c'] },
  q3: { type: 'bool', value: false },
  q5: { type: 'text', value: 'Canberra' },
  q7: { type: 'pairs', pairs: [['l1', 'r1']] },
};

export function install(scenario: string): void {
  const params = new URLSearchParams(location.search);
  setMediaResolver((id) => PICTURES[id] ?? id);
  const lang = params.get('lang');
  localStorage.clear();
  if (lang) localStorage.setItem('airquiz.locale', lang);
  seed(scenario, Number(params.get('q') ?? 0));
  fakeFetch(scenario);
  fakeSocket(scenario);
}

function seed(scenario: string, question: number) {
  if (['join', 'details', 'full'].includes(scenario)) return;
  const identity = { code: '482913', participantId: 'p1', token: 'mock' };
  localStorage.setItem('airquiz.play', JSON.stringify(identity));
  const progress = { index: question, review: false, flags: ['q4'], briefed: true };
  localStorage.setItem('airquiz.exam.p1', JSON.stringify(progress));
}

function fakeFetch(scenario: string) {
  const real = window.fetch.bind(window);
  const info: JoinInfo = {
    code: '482913',
    title: TITLE,
    organisation: ORGANISATION,
    mode: 'exam',
    status: 'lobby',
    fields: [
      { id: 'class', label: 'Class', required: true, choices: ['10A', '10B', '10C'] },
      { id: 'number', label: 'Student number', required: false, choices: [] },
    ],
  };
  const reply = (body: unknown, status = 200) => new Response(JSON.stringify(body), { status });
  window.fetch = async (input, init) => {
    const url = String(input);
    if (!url.startsWith('/api/join/')) return real(input, init);
    if (scenario === 'full') return reply({ code: 'session_full', message: '' }, 409);
    if (init?.method === 'POST') {
      return reply({ participant_id: 'p1', token: 'mock', pending: false });
    }
    if (!url.endsWith('482913')) return reply({ code: 'not_found', message: '' }, 404);
    return reply(info);
  };
}

function playState(scenario: string): PlayState {
  const live = ['live', 'reveal', 'board'].includes(scenario);
  return {
    title: TITLE,
    organisation: ORGANISATION,
    code: '482913',
    mode: live ? 'live' : 'exam',
    status:
      scenario === 'lobby'
        ? 'lobby'
        : scenario === 'paused'
          ? 'paused'
          : scenario === 'over' || scenario === 'results'
            ? 'ended'
            : 'running',
    ends_at: Date.now() + (scenario === 'lastminute' ? 48_000 : 862_000),
    paused_remaining_ms: scenario === 'paused' ? 512_000 : null,
    allow_back: scenario !== 'noback',
    track_focus: true,
    released: scenario === 'results',
    submitted: scenario === 'submitted',
  };
}

function liveMessage(phase: LivePhase): PlayServerMessage {
  const question = PAPER[0] as (typeof PAPER)[number];
  return {
    type: 'live',
    server_time: Date.now(),
    view: {
      index: 2,
      total: 10,
      phase,
      closes_at: phase === 'open' ? Date.now() + 24_000 : null,
      question,
      reveal:
        phase === 'open'
          ? null
          : {
              solution: { answer: { type: 'choice', id: 'b' }, text: 'Carbon dioxide' },
              distribution: [
                { key: 'a', label: 'Oxygen', count: 7, correct: false },
                { key: 'b', label: 'Carbon dioxide', count: 18, correct: true },
                { key: 'c', label: 'Nitrogen', count: 3, correct: false },
                { key: 'd', label: 'Hydrogen', count: 1, correct: false },
              ],
              answered: 29,
              your_grade: { verdict: 'correct', points: 1, max_points: 1 },
              explanation: 'Plants use carbon dioxide and water to make sugar.',
            },
      leaderboard: ['Amel B.', 'Sam Okafor', 'Lina Haddad', 'Diego Ruiz', 'Mei Chen'].map(
        (name, i) => ({ rank: i + 1, name, score: 2900 - i * 240, you: i === 2 }),
      ),
    },
  };
}

function script(scenario: string): PlayServerMessage[] {
  if (scenario === 'pending') return [{ type: 'pending' }];
  if (scenario === 'removed') return [{ type: 'bye', reason: 'removed' }];
  if (scenario === 'replaced') return [{ type: 'bye', reason: 'replaced' }];
  const answered = ['exam', 'noback', 'offline', 'lastminute', 'paused'].includes(scenario);
  const messages: PlayServerMessage[] = [
    {
      type: 'welcome',
      participant_id: 'p1',
      name: 'Lina Haddad',
      state: playState(scenario),
      answers: answered ? ANSWERS : {},
      server_time: Date.now(),
    },
  ];
  if (scenario === 'live') messages.push(liveMessage('open'));
  else if (scenario === 'reveal') messages.push(liveMessage('revealed'));
  else if (scenario === 'board') messages.push(liveMessage('leaderboard'));
  else if (scenario === 'results') {
    messages.push({
      type: 'results',
      result: {
        points: 4.5,
        max_points: 16,
        percent: 28.125,
        passed: false,
        pending: 1,
        items: RESULT_ITEMS,
      },
    });
  } else if (answered) messages.push({ type: 'paper', questions: PAPER });
  return messages;
}

function fakeSocket(scenario: string) {
  const Real = window.WebSocket;
  let connections = 0;

  class Fake implements SocketLike {
    onopen: SocketLike['onopen'] = null;
    onmessage: SocketLike['onmessage'] = null;
    onclose: SocketLike['onclose'] = null;
    onerror: SocketLike['onerror'] = null;

    constructor() {
      connections += 1;
      // Offline: the first link drops once the paper is in, and none follows.
      if (scenario === 'offline' && connections > 1) return;
      setTimeout(() => this.onopen?.(), 30);
    }

    private reply(message: PlayServerMessage, after = 40) {
      setTimeout(() => this.onmessage?.({ data: JSON.stringify(message) }), after);
    }

    send(data: string) {
      const message = JSON.parse(data) as PlayClientMessage;
      if (message.type === 'ping') this.reply({ type: 'pong', server_time: Date.now() });
      if (message.type === 'hello') {
        for (const next of script(scenario)) this.reply(next);
        if (scenario === 'offline') setTimeout(() => this.onclose?.(), 300);
      }
      if (message.type === 'answer') {
        this.reply({ type: 'ack', question_id: message.question_id, seq: message.seq }, 150);
      }
      if (message.type === 'submit') {
        const state = { ...playState(scenario), submitted: true };
        this.reply({ type: 'state', state, server_time: Date.now() }, 500);
      }
    }

    close() {
      this.onmessage = null;
    }
  }

  // Vite's own socket keeps the real implementation.
  window.WebSocket = new Proxy(Real, {
    construct: (target, args: [string, string?]) =>
      args[0].includes('/ws/play') ? new Fake() : new target(...args),
  });
}
