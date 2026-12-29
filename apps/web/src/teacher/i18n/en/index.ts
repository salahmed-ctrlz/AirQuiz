import common from './common';
import editor from './editor';
import quizzes from './quizzes';
import report from './report';
import run from './run';
import sessions from './sessions';
import settings from './settings';
import share from './share';

export default {
  ...common,
  ...share,
  ...quizzes,
  ...editor,
  ...sessions,
  ...run,
  ...report,
  ...settings,
};
