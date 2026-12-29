import { describe, expect, it } from 'vitest';
import { parseRoute, paths } from './routes';

describe('parseRoute', () => {
  it('reads every screen back from the paths it builds', () => {
    expect(parseRoute(paths.quizzes())).toEqual({ name: 'quizzes' });
    expect(parseRoute(paths.editor('a b'))).toEqual({ name: 'editor', id: 'a b' });
    expect(parseRoute(paths.session('s1'))).toEqual({ name: 'session', id: 's1' });
    expect(parseRoute(paths.report('s1'))).toEqual({ name: 'report', id: 's1' });
    expect(parseRoute(paths.projector('s1'))).toEqual({ name: 'projector', id: 's1' });
    expect(parseRoute(paths.about())).toEqual({ name: 'about' });
    expect(parseRoute('/teacher/sessions/new', 'quiz=q1')).toEqual({
      name: 'newSession',
      quizId: 'q1',
    });
  });

  it('accepts the file name the dev server uses', () => {
    expect(parseRoute('/teacher.html')).toEqual({ name: 'quizzes' });
  });

  it('does not guess at unknown or malformed paths', () => {
    expect(parseRoute('/teacher/nope')).toEqual({ name: 'notFound' });
    expect(parseRoute('/teacher/sessions/a/b/c')).toEqual({ name: 'notFound' });
    expect(parseRoute('/teacher/quizzes/%E0%A4%A')).toEqual({
      name: 'editor',
      id: '%E0%A4%A',
    });
  });
});
