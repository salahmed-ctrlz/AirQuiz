import type { AppSettings } from '@shared/api/types/AppSettings';
import type { CreateSessionRequest } from '@shared/api/types/CreateSessionRequest';
import type { GradeRequest } from '@shared/api/types/GradeRequest';
import type { ImageRef } from '@shared/api/types/ImageRef';
import type { ImportResult } from '@shared/api/types/ImportResult';
import type { NetworkStatus } from '@shared/api/types/NetworkStatus';
import type { ParticipantAction } from '@shared/api/types/ParticipantAction';
import type { Quiz } from '@shared/api/types/Quiz';
import type { RejoinRequest } from '@shared/api/types/RejoinRequest';
import type { SessionAction } from '@shared/api/types/SessionAction';
import type { SheetRow } from '@shared/api/types/SheetRow';
import type { TeachServerMessage } from '@shared/api/types/TeachServerMessage';
import type { User } from '@shared/api/types/User';
import { newId } from '../features/editor/model';
import { seedQuizzes } from './data';
import { liveView } from './live';
import { buildReport } from './report';
import { Refusal } from './server';
import {
  answerNext,
  createSession,
  defaultSettings,
  join,
  type MockSession,
  progress,
  start,
  submit,
} from './sessions';
import { checkQuiz } from './validate';

export interface Options {
  /** People in the running exam. */
  people: number;
  /** Questions in the long mock exam; 0 runs the short quiz. */
  questions: number;
  empty: boolean;
  hosted: boolean;
  offline: boolean;
  setup: boolean;
  signedOut: boolean;
  shared: boolean;
}

export class World {
  quizzes: Quiz[];
  sessions = new Map<string, MockSession>();
  rejoins = new Map<string, RejoinRequest[]>();
  images = new Map<string, string>();
  users: User[];
  network: NetworkStatus;
  settings: AppSettings;
  hosted: boolean;
  needsSetup: boolean;
  signedOut: boolean;
  signedIn: boolean;
  /** Set by the fake socket. */
  broadcast: (message: TeachServerMessage) => void = () => {};
  watched: string | null = null;

  constructor(options: Options) {
    this.hosted = options.hosted;
    this.needsSetup = options.setup;
    this.signedOut = options.signedOut;
    this.signedIn = !options.setup && !options.signedOut;
    this.quizzes = options.empty ? [] : seedQuizzes(options.questions);
    this.settings = {
      organisation: 'Northfield Secondary School',
      session_defaults: { ...defaultSettings(), join_fields: [] },
      share_on_launch: false,
    };
    this.users = [
      { id: 'u1', username: 'teacher', display_name: 'Nadia Cherif', role: 'admin' },
      { id: 'u2', username: 'mbernard', display_name: 'Marc Bernard', role: 'teacher' },
    ].map((u) => ({ ...u, disabled: false, created_at: 0 }) as User);
    this.network = seedNetwork(options);
    if (!options.empty) this.seedSessions(options);
  }

  private seedSessions(options: Options) {
    const bio = this.quizzes[0] as Quiz;
    const long = this.quizzes.find((q) => q.id === 'q-long') ?? bio;

    const done = createSession('done', bio, defaultSettings(), 'Biology test, class 10A and 10B');
    join(done, 28);
    start(done);
    progress(done, 1.4);
    done.session.status = 'ended';
    done.session.ended_at = Date.now() - 86_400_000;
    done.rows = done.rows.map((r) => ({ ...r, status: 'submitted' }));

    const run = createSession('run', long, defaultSettings(), 'Biology mock exam');
    join(run, options.people);
    start(run);
    progress(run, 0.55);
    run.rows = run.rows.map((r, i) => ({
      ...r,
      online: i % 13 !== 5,
      focus_losses: i % 11 === 3 ? 2 : 0,
      away_ms: i % 11 === 3 ? 41_000 : 0,
    }));
    run.session.ends_at = Date.now() + 8 * 60_000 + 12_000;
    const late = run.rows[5];
    if (late) this.rejoins.set('run', [{ participant_id: late.id, name: late.name, at: Date.now() }]);

    const lobby = createSession('lobby', bio, defaultSettings(), 'Cells and organs, period 3');
    join(lobby, 17);
    const live = createSession(
      'live',
      bio,
      { ...defaultSettings(), mode: 'live', shuffle_questions: false },
      'Friday recap',
    );
    join(live, 22);
    for (const mock of [run, lobby, live, done]) this.sessions.set(mock.session.id, mock);
  }

  saveQuiz(quiz: Quiz): Quiz {
    const issues = checkQuiz(quiz);
    if (issues.length) throw new Refusal(422, 'invalid', issues);
    const now = Math.max(Date.now(), quiz.updated_at + 1);
    const saved = { ...quiz, updated_at: now, created_at: quiz.created_at || now };
    this.quizzes = [saved, ...this.quizzes.filter((q) => q.id !== saved.id)];
    return saved;
  }

  importFile(filename: string): ImportResult {
    const source = this.quizzes[0] ?? (seedQuizzes(0)[0] as Quiz);
    return {
      format: 'gift',
      quizzes: [{ ...structuredClone(source), id: '', title: filename.replace(/\.\w+$/, '') }],
      warnings: [
        { at: 3, message: 'Feedback text was not imported.' },
        { at: 7, message: 'Weighted answers were turned into several correct options.' },
      ],
    };
  }

  async addImage(blob: Blob): Promise<ImageRef> {
    const bitmap = await createImageBitmap(blob);
    const id = `${newId()}.webp`;
    this.images.set(id, URL.createObjectURL(blob));
    return { id, alt: '', width: bitmap.width, height: bitmap.height };
  }

  report(id: string) {
    const mock = this.sessions.get(id);
    if (!mock) throw new Refusal(404, 'not_found');
    return buildReport(mock);
  }

  newSession(request: CreateSessionRequest) {
    const quiz = this.quizzes.find((q) => q.id === request.quiz_id);
    if (!quiz) throw new Refusal(404, 'not_found');
    const mock = createSession(newId(), quiz, request.settings, request.title ?? quiz.title);
    mock.session.created_at = Date.now();
    this.sessions.set(mock.session.id, mock);
    return mock.session;
  }

  /** Tells whoever is watching what changed. */
  changed(mock: MockSession, rows: SheetRow[], removed: string[] = []) {
    if (this.watched !== mock.session.id) return;
    this.broadcast({
      type: 'delta',
      session: { ...mock.session },
      rows,
      removed,
      rejoin_requests: this.rejoins.get(mock.session.id) ?? [],
      server_time: Date.now(),
    });
    this.sendLive(mock);
  }

  sendLive(mock: MockSession) {
    const view = liveView(mock);
    if (!view) return;
    const online = mock.rows.filter((r) => r.online).length;
    const answered = mock.responses.filter((r) => r.question_id === view.question.id).length;
    this.broadcast({ type: 'live', view, answered, online });
  }

  act(mock: MockSession, action: SessionAction) {
    const { session } = mock;
    const now = Date.now();
    const open = (index: number) => {
      const seconds = mock.questions[index]?.time_limit_s ?? session.settings.live_seconds;
      session.live = { index, phase: 'open', opened_at: now, closes_at: now + seconds * 1000 };
    };
    switch (action.action) {
      case 'start':
        start(mock);
        if (session.settings.mode === 'live') open(0);
        break;
      case 'pause':
        session.paused_remaining_ms = session.ends_at ? session.ends_at - now : null;
        session.status = 'paused';
        break;
      case 'resume':
        session.ends_at = session.paused_remaining_ms ? now + session.paused_remaining_ms : null;
        session.status = 'running';
        break;
      case 'add_time':
        if (session.status === 'paused') {
          session.paused_remaining_ms =
            (session.paused_remaining_ms ?? 0) + action.minutes * 60_000;
        } else if (session.ends_at) session.ends_at += action.minutes * 60_000;
        break;
      case 'end':
        session.status = 'ended';
        session.ended_at = now;
        session.released = session.settings.auto_release;
        break;
      case 'reopen':
        session.status = 'running';
        session.ends_at = now + action.minutes * 60_000;
        break;
      case 'release':
      case 'unrelease':
        session.released = action.action === 'release';
        break;
      case 'reset':
        session.status = 'lobby';
        session.live = null;
        mock.rows = [];
        mock.responses = [];
        break;
      case 'live_next':
        open((session.live?.index ?? -1) + 1);
        break;
      case 'live_reveal':
        if (session.live) session.live = { ...session.live, phase: 'revealed', closes_at: null };
        break;
      case 'live_leaderboard':
        if (session.live) session.live = { ...session.live, phase: 'leaderboard' };
        break;
    }
    this.changed(mock, mock.rows);
    return { ...session };
  }

  actOn(mock: MockSession, id: string, action: ParticipantAction) {
    const at = mock.rows.findIndex((r) => r.id === id);
    const row = mock.rows[at];
    if (!row) throw new Refusal(404, 'not_found');
    if (action.action === 'remove') {
      mock.rows.splice(at, 1);
      this.changed(mock, [], [id]);
      return;
    }
    if (action.action === 'approve_rejoin' || action.action === 'deny_rejoin') {
      this.rejoins.delete(mock.session.id);
    } else if (action.action === 'rename') row.name = action.name;
    else if (action.action === 'add_time') row.extra_minutes += action.minutes;
    else if (action.action === 'force_submit') submit(mock, at);
    else if (action.action === 'unsubmit') row.status = 'working';
    const next = { ...(mock.rows[at] as SheetRow) };
    mock.rows[at] = next;
    this.changed(mock, [next]);
  }

  grade(mock: MockSession, request: GradeRequest) {
    const found = mock.responses.find(
      (r) =>
        r.participant_id === request.participant_id && r.question_id === request.question_id,
    );
    const at = mock.rows.findIndex((r) => r.id === request.participant_id);
    const row = mock.rows[at];
    if (!found || !row) throw new Refusal(404, 'not_found');
    const max = found.grade.max_points;
    const verdict = request.points >= max ? 'correct' : request.points > 0 ? 'partial' : 'incorrect';
    const wasPending = found.grade.verdict === 'pending' ? 1 : 0;
    mock.rows[at] = {
      ...row,
      points: row.points - found.grade.points + request.points,
      pending: row.pending - wasPending,
      cells: row.cells.map((c) =>
        c.question_id === request.question_id ? { ...c, verdict } : c,
      ),
    };
    const next = {
      ...found,
      grade: { verdict, points: request.points, max_points: max },
      manual: true,
      comment: request.comment,
    } as const;
    mock.responses[mock.responses.indexOf(found)] = next;
    return next;
  }

  /** A few people answer, as they would in half a second of a real exam. */
  tick() {
    const mock = this.watched ? this.sessions.get(this.watched) : null;
    if (!mock || mock.session.status !== 'running' || mock.rows.length === 0) return;
    const changed = new Map<string, SheetRow>();
    const busy = Math.ceil(mock.rows.length / 40);
    for (let i = 0; i < busy; i++) {
      const index = Math.floor(mock.random() * mock.rows.length);
      const live = mock.session.live;
      if (mock.session.settings.mode === 'live' && live?.phase !== 'open') break;
      const row = answerNext(mock, index);
      if (row) changed.set(row.id, row);
    }
    if (changed.size) this.changed(mock, [...changed.values()]);
  }
}

function seedNetwork(options: Options): NetworkStatus {
  const nic = (
    id: string,
    label: string,
    kind: NetworkStatus['interfaces'][number]['kind'],
    address: string,
    usable = true,
    recommended = false,
  ) => ({ id, label, adapter: id, kind, address, usable, recommended });
  const interfaces = options.offline
    ? []
    : [
        nic('wlan', 'Northfield-Staff', 'wifi', '192.168.1.42', true, true),
        nic('eth', 'Ethernet', 'ethernet', '10.20.4.17'),
        nic('tun', 'WireGuard', 'vpn', '10.8.0.2', false),
        nic('vm', 'vEthernet (WSL)', 'virtual', '172.28.16.1', false),
      ];
  return {
    can_share: !options.hosted,
    interfaces: options.hosted ? [] : interfaces,
    sharing: options.shared
      ? {
          interface_id: 'wlan',
          label: 'Northfield-Staff',
          address: '192.168.1.42',
          port: 80,
          url: 'http://192.168.1.42',
          friendly_url: 'http://airquiz.local',
          devices_seen: 24,
        }
      : null,
    public_url: options.hosted ? 'https://quiz.northfield.example' : null,
    lost: false,
  };
}
