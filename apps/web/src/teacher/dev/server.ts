import type { AppSettings } from '@shared/api/types/AppSettings';
import type { ErrorCode } from '@shared/api/types/ErrorCode';
import type { Issue } from '@shared/api/types/Issue';
import type { NetworkStatus } from '@shared/api/types/NetworkStatus';
import type { Quiz } from '@shared/api/types/Quiz';
import type { QuizSummary } from '@shared/api/types/QuizSummary';
import type { SessionListItem } from '@shared/api/types/SessionListItem';
import type { User } from '@shared/api/types/User';
import { newId } from '../features/editor/model';
import type { World } from './world';

export class Refusal extends Error {
  constructor(
    readonly status: number,
    readonly code: ErrorCode,
    readonly issues: Issue[] = [],
  ) {
    super(code);
  }
}

const summary = (q: Quiz): QuizSummary => ({
  id: q.id,
  title: q.title,
  description: q.description,
  tags: q.tags,
  question_count: q.questions.length,
  total_points: q.questions.reduce((sum, x) => sum + x.points, 0),
  updated_at: q.updated_at,
});

function quizzes(world: World, method: string, parts: string[], query: URLSearchParams, body: any) {
  const [id, sub] = parts;
  if (!id) {
    if (method === 'POST') return world.saveQuiz({ ...body, id: newId(), updated_at: 0 });
    const q = (query.get('q') ?? '').toLowerCase();
    return world.quizzes
      .filter((quiz) => quiz.title.toLowerCase().includes(q))
      .sort((a, b) => b.updated_at - a.updated_at)
      .map(summary);
  }
  if (id === 'import') return world.importFile(query.get('filename') ?? '');
  const quiz = world.quizzes.find((x) => x.id === id);
  if (!quiz) throw new Refusal(404, 'not_found');
  if (sub === 'duplicate') {
    return world.saveQuiz({ ...structuredClone(quiz), id: newId(), title: `${quiz.title} (copy)` });
  }
  if (method === 'DELETE') {
    world.quizzes = world.quizzes.filter((x) => x.id !== id);
    return undefined;
  }
  if (method === 'PUT') {
    if (body.updated_at !== quiz.updated_at) throw new Refusal(409, 'conflict');
    return world.saveQuiz(body);
  }
  return quiz;
}

function sessions(world: World, method: string, parts: string[], body: any) {
  const [id, sub, participant] = parts;
  if (!id) {
    if (method === 'POST') return world.newSession(body);
    return [...world.sessions.values()].map((mock): SessionListItem => {
      const report = world.report(mock.session.id);
      return {
        ...mock.session,
        participants: mock.rows.length,
        average_percent: mock.session.status === 'ended' ? report.summary.mean_percent : null,
        pending: report.summary.pending,
      };
    });
  }
  const mock = world.sessions.get(id);
  if (!mock) throw new Refusal(404, 'not_found');
  if (method === 'DELETE') {
    world.sessions.delete(id);
    return undefined;
  }
  if (sub === 'actions') return world.act(mock, body);
  if (sub === 'settings') {
    mock.session.settings = body;
    world.changed(mock, []);
    return mock.session;
  }
  if (sub === 'participants' && participant) return world.actOn(mock, participant, body);
  if (sub === 'report') return world.report(id);
  if (sub === 'grades') return world.grade(mock, body);
  return {
    session: mock.session,
    questions: mock.questions,
    rows: mock.rows,
    rejoin_requests: world.rejoins.get(id) ?? [],
  };
}

function network(world: World, method: string, sub: string | undefined, body: any): NetworkStatus {
  if (sub === 'share') {
    const nic = world.network.interfaces.find((n) => n.id === body?.interface_id);
    if (method === 'POST' && !nic) throw new Refusal(409, 'network_unavailable');
    world.network = {
      ...world.network,
      lost: false,
      sharing:
        method === 'POST' && nic
          ? {
              interface_id: nic.id,
              label: nic.label,
              address: nic.address,
              port: 80,
              url: `http://${nic.address}`,
              friendly_url: 'http://airquiz.local',
              devices_seen: world.sessions.size ? 24 : 0,
            }
          : null,
    };
    world.broadcast({ type: 'network', status: world.network });
  }
  return world.network;
}

export function handle(world: World, method: string, url: URL, body: any): unknown {
  const [, , head, ...rest] = url.pathname.split('/');
  const owner: User = world.users[0] as User;
  if (head === 'auth') {
    if (rest[0] === 'status') {
      return {
        mode: world.hosted ? 'hosted' : 'local',
        user: world.signedIn ? owner : null,
        needs_setup: world.needsSetup,
        can_use_local: !world.hosted && !world.signedOut,
        version: '2.0.0',
      };
    }
    if (rest[0] === 'logout') {
      world.signedIn = false;
      return undefined;
    }
    if (rest[0] === 'password') return undefined;
    if (rest[0] === 'login' && body.password === 'wrong') throw new Refusal(401, 'unauthorized');
    world.signedIn = true;
    world.needsSetup = false;
    return owner;
  }
  if (head === 'users') {
    const [id] = rest;
    if (!id && method === 'GET') return world.users;
    if (!id) {
      const user = { ...body, id: newId(), disabled: false, created_at: Date.now() };
      world.users.push(user);
      return user;
    }
    if (method === 'DELETE') {
      world.users = world.users.filter((u) => u.id !== id);
      return undefined;
    }
    const user = world.users.find((u) => u.id === id);
    if (user && typeof body.disabled === 'boolean') user.disabled = body.disabled;
    return user;
  }
  if (head === 'quizzes') return quizzes(world, method, rest, url.searchParams, body);
  if (head === 'sessions') return sessions(world, method, rest, body);
  if (head === 'network') return network(world, method, rest[0], body);
  if (head === 'settings') {
    if (method === 'PUT') world.settings = body as AppSettings;
    return world.settings;
  }
  if (head === 'media') return world.addImage(body as Blob);
  if (head === 'quit' || head === 'restore') return undefined;
  throw new Refusal(404, 'not_found');
}
