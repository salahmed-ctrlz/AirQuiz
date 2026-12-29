/** Every screen of the teacher app, as data. Kept free of the DOM so it can be tested. */
export type Route =
  | { name: 'quizzes' }
  | { name: 'editor'; id: string }
  | { name: 'sessions' }
  | { name: 'newSession'; quizId: string | null }
  | { name: 'session'; id: string }
  | { name: 'report'; id: string }
  | { name: 'projector'; id: string }
  | { name: 'settings' }
  | { name: 'about' }
  | { name: 'notFound' };

export const BASE = '/teacher';

export function parseRoute(path: string, query = ''): Route {
  // `teacher.html` is what the dev server serves when the path has no rewrite.
  const rest = path.replace(/^\/teacher(\.html)?/, '');
  const parts = rest.split('/').filter(Boolean).map(safeDecode);
  const [head, second, third] = parts;
  if (parts.length > 3) return { name: 'notFound' };
  if (!head) return { name: 'quizzes' };
  if (head === 'quizzes' && !third) {
    return second ? { name: 'editor', id: second } : { name: 'quizzes' };
  }
  if (head === 'sessions') {
    if (!second) return { name: 'sessions' };
    if (second === 'new' && !third) {
      return { name: 'newSession', quizId: new URLSearchParams(query).get('quiz') };
    }
    if (!third) return { name: 'session', id: second };
    if (third === 'report') return { name: 'report', id: second };
  }
  if (head === 'projector' && second && !third) return { name: 'projector', id: second };
  if (head === 'settings' && !third) {
    if (!second) return { name: 'settings' };
    if (second === 'about') return { name: 'about' };
  }
  return { name: 'notFound' };
}

function safeDecode(part: string): string {
  try {
    return decodeURIComponent(part);
  } catch {
    return part;
  }
}

const at = (...parts: string[]) => [BASE, ...parts.map(encodeURIComponent)].join('/');

export const paths = {
  quizzes: () => BASE,
  editor: (id: string) => at('quizzes', id),
  sessions: () => at('sessions'),
  newSession: (quizId?: string) =>
    quizId ? `${at('sessions', 'new')}?quiz=${encodeURIComponent(quizId)}` : at('sessions', 'new'),
  session: (id: string) => at('sessions', id),
  report: (id: string) => at('sessions', id, 'report'),
  projector: (id: string) => at('projector', id),
  settings: () => at('settings'),
  about: () => at('settings', 'about'),
};
