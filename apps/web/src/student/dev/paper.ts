import type { Choice } from '@shared/api/types/Choice';
import type { PaperQuestion } from '@shared/api/types/PaperQuestion';
import type { ResultItem } from '@shared/api/types/ResultItem';

const c = (id: string, text: string, picture?: string): Choice => ({
  id,
  text,
  image: picture ? { id: picture, alt: `A ${picture}`, width: 160, height: 120 } : null,
});

const base = { image: null, points: 1 };

/** One question of every kind, mixed subjects, one of them in Arabic. */
export const PAPER: PaperQuestion[] = [
  {
    ...base,
    id: 'q1',
    type: 'single_choice',
    prompt: 'Which gas do plants take in from the air during photosynthesis?',
    options: [c('a', 'Oxygen'), c('b', 'Carbon dioxide'), c('c', 'Nitrogen'), c('d', 'Hydrogen')],
  },
  {
    ...base,
    id: 'q2',
    points: 2,
    type: 'multiple_choice',
    prompt: 'Which of these numbers are **prime**?',
    options: [c('a', '2'), c('b', '9'), c('c', '17'), c('d', '21')],
  },
  {
    ...base,
    id: 'q3',
    type: 'true_false',
    prompt: 'A fire extinguisher filled with water is safe to use on an electrical fire.',
  },
  {
    ...base,
    id: 'q4',
    points: 2,
    type: 'numeric',
    unit: 'cm',
    prompt: 'How long is the side marked `?`',
    image: {
      id: 'triangle',
      alt: 'A right triangle with sides 8 cm and 6 cm',
      width: 400,
      height: 260,
    },
  },
  {
    ...base,
    id: 'q5',
    type: 'short_answer',
    prompt: 'What is the capital of Australia?',
  },
  {
    ...base,
    id: 'q6',
    points: 3,
    type: 'ordering',
    prompt: 'Put these events in order, earliest first.',
    items: [
      c('m', 'First person walks on the Moon'),
      c('p', 'The printing press is built in Europe'),
      c('w', 'The World Wide Web opens to the public'),
      c('f', 'The first powered flight'),
    ],
  },
  {
    ...base,
    id: 'q7',
    points: 3,
    type: 'matching',
    prompt: 'Match each name to its shape.',
    left: [c('l1', 'Circle'), c('l2', 'Square'), c('l3', 'Hexagon')],
    right: [c('r2', '', 'square'), c('r3', '', 'hexagon'), c('r1', '', 'circle')],
  },
  {
    ...base,
    id: 'q8',
    points: 4,
    type: 'open_text',
    max_chars: 400,
    prompt: 'A colleague leaves a box in front of a fire exit. What do you do, and why?',
  },
  {
    ...base,
    id: 'q9',
    points: 0,
    type: 'poll',
    multiple: false,
    prompt: 'How ready did you feel for this quiz?',
    options: [c('a', 'Very ready'), c('b', 'Somewhat'), c('c', 'Not at all')],
  },
  {
    ...base,
    id: 'q10',
    type: 'single_choice',
    prompt: 'ما نتيجة هذه الشيفرة؟\n```\nx = 3\nprint(x * 2)\n```',
    options: [c('a', '6'), c('b', '33'), c('c', '9'), c('d', 'خطأ في التنفيذ')],
  },
];

const item = (
  index: number,
  rest: Omit<ResultItem, 'question' | 'explanation' | 'comment'> & Partial<ResultItem>,
): ResultItem => ({
  question: PAPER[index] as PaperQuestion,
  explanation: '',
  comment: '',
  ...rest,
});

export const RESULT_ITEMS: ResultItem[] = [
  item(0, {
    answer: { type: 'choice', id: 'b' },
    grade: { verdict: 'correct', points: 1, max_points: 1 },
    solution: { answer: { type: 'choice', id: 'b' }, text: 'Carbon dioxide' },
    explanation: 'Plants use carbon dioxide and water to make sugar, and release oxygen.',
  }),
  item(1, {
    answer: { type: 'choices', ids: ['a', 'b'] },
    grade: { verdict: 'partial', points: 0.5, max_points: 2 },
    solution: { answer: { type: 'choices', ids: ['a', 'c'] }, text: '2, 17' },
    explanation: '9 is 3 times 3, so it is not prime.',
  }),
  item(3, {
    answer: { type: 'number', value: 12 },
    grade: { verdict: 'incorrect', points: 0, max_points: 2 },
    solution: { answer: { type: 'number', value: 10 }, text: '10 cm' },
    explanation: 'Square both short sides, add them, then take the root.',
  }),
  item(5, {
    answer: { type: 'order', ids: ['p', 'f', 'w', 'm'] },
    grade: { verdict: 'partial', points: 2, max_points: 3 },
    solution: { answer: { type: 'order', ids: ['p', 'f', 'm', 'w'] }, text: '' },
  }),
  item(6, {
    answer: {
      type: 'pairs',
      pairs: [
        ['l1', 'r1'],
        ['l2', 'r3'],
      ],
    },
    grade: { verdict: 'partial', points: 1, max_points: 3 },
    solution: {
      answer: {
        type: 'pairs',
        pairs: [
          ['l1', 'r1'],
          ['l2', 'r2'],
          ['l3', 'r3'],
        ],
      },
      text: '',
    },
  }),
  item(7, {
    answer: {
      type: 'text',
      value: 'I move it, then tell the person why the exit must stay clear.',
    },
    grade: { verdict: 'pending', points: 0, max_points: 4 },
    solution: { answer: null, text: '' },
    comment: 'Good. Also say who you would report it to.',
  }),
  item(4, {
    answer: null,
    grade: { verdict: 'blank', points: 0, max_points: 1 },
    solution: { answer: { type: 'text', value: 'Canberra' }, text: 'Canberra' },
  }),
];
