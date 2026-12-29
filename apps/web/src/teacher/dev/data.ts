import type { Question } from '@shared/api/types/Question';
import type { Quiz } from '@shared/api/types/Quiz';

const choice = (id: string, text: string) => ({ id, text, image: null });

type Base = Omit<Question, 'type'>;
const base = (id: string, prompt: string, points = 1): Base => ({
  id,
  prompt,
  image: null,
  points,
  explanation: '',
  tags: [],
  time_limit_s: null,
});

const single = (id: string, prompt: string, options: string[], right = 0): Question => ({
  ...base(id, prompt),
  type: 'single_choice',
  options: options.map((text, i) => choice(`${id}-${i}`, text)),
  correct: `${id}-${right}`,
});

const BIOLOGY: Question[] = [
  single('b1', 'Which part of the cell holds most of its DNA?', [
    'The nucleus',
    'The membrane',
    'A ribosome',
    'The cytoplasm',
  ]),
  {
    ...base('b2', 'Which of these are found in a plant cell but **not** an animal cell?', 2),
    type: 'multiple_choice',
    options: [
      choice('b2-0', 'Cell wall'),
      choice('b2-1', 'Chloroplast'),
      choice('b2-2', 'Mitochondrion'),
      choice('b2-3', 'Nucleus'),
    ],
    correct: ['b2-0', 'b2-1'],
    partial_credit: true,
  },
  {
    ...base('b3', 'Red blood cells have a nucleus when fully grown.'),
    type: 'true_false',
    correct: false,
  },
  {
    ...base('b4', 'What gas do plants take in during photosynthesis?'),
    type: 'short_answer',
    accepted: ['carbon dioxide', 'CO2'],
    case_sensitive: false,
    accent_sensitive: false,
  },
  {
    ...base('b5', 'A cell is magnified 400 times. It appears 2 cm wide. How wide is it, in µm?', 2),
    type: 'numeric',
    value: 50,
    tolerance: 1,
    unit: 'µm',
  },
  {
    ...base('b6', 'Put the stages of mitosis in order.', 2),
    type: 'ordering',
    items: ['Prophase', 'Metaphase', 'Anaphase', 'Telophase'].map((t, i) => choice(`b6-${i}`, t)),
    partial_credit: true,
  },
  {
    ...base('b7', 'Match each organelle with what it does.', 2),
    type: 'matching',
    pairs: [
      { left: choice('b7-l0', 'Ribosome'), right: choice('b7-r0', 'Builds proteins') },
      { left: choice('b7-l1', 'Mitochondrion'), right: choice('b7-r1', 'Releases energy') },
      { left: choice('b7-l2', 'Vacuole'), right: choice('b7-r2', 'Stores water') },
    ],
    partial_credit: true,
  },
  {
    ...base('b8', 'Explain why a red blood cell has a large surface area for its volume.', 4),
    type: 'open_text',
    max_chars: 600,
    guidance:
      'Look for: biconcave shape, faster diffusion of oxygen, short distance to the centre.',
  },
  single('b9', 'Which organ filters urea from the blood?', ['Kidney', 'Liver', 'Lung', 'Pancreas']),
  single('b10', 'Enzymes are mostly made of', ['Protein', 'Fat', 'Starch', 'Water']),
];

const quiz = (id: string, title: string, questions: Question[], days: number): Quiz => {
  const at = Date.now() - days * 86_400_000;
  return {
    id,
    title,
    description: '',
    tags: [],
    questions,
    created_at: at - 86_400_000,
    updated_at: at,
  };
};

export function seedQuizzes(length: number): Quiz[] {
  const long = Array.from({ length }, (_, i) => {
    const source = BIOLOGY[i % BIOLOGY.length] as Question;
    return { ...source, id: `${source.id}x${i}` };
  });
  return [
    quiz('q-bio', 'Year 10 biology: cells and organs', BIOLOGY, 1),
    quiz(
      'q-fr',
      'Vocabulaire : au marché',
      [
        single('f1', 'Comment dit-on « apple » ?', ['une pomme', 'une poire', 'une pêche']),
        single('f2', 'Où achète-t-on du pain ?', ['à la boulangerie', 'à la pharmacie']),
      ],
      6,
    ),
    quiz('q-ar', 'الرياضيات: الكسور', [single('a1', 'ما هو نصف العدد ١٨؟', ['9', '8', '6'])], 13),
    quiz('q-safety', 'Forklift safety refresher', BIOLOGY.slice(0, 4), 34),
    ...(length > 0 ? [quiz('q-long', 'End of term mock exam', long, 2)] : []),
  ];
}

export const FIRST = [
  'Amina',
  'Lucas',
  'Yasmine',
  'Mateo',
  'Sofia',
  'Ibrahim',
  'Chloé',
  'Omar',
  'Elena',
  'Noah',
  'Lina',
  'Diego',
  'Meriem',
  'Hugo',
  'Aya',
  'Samuel',
  'Nour',
  'Emma',
  'Karim',
  'Lucía',
  'Rania',
  'Adam',
  'Inès',
  'Yusuf',
  'Marta',
  'Anis',
  'Clara',
  'Bilal',
  'Sara',
  'Tom',
];
export const LAST = [
  'Benali',
  'Martin',
  'Haddad',
  'García',
  'Cherif',
  'Dubois',
  'Mansouri',
  'López',
  'Kaci',
  'Bernard',
  'Saidi',
  'Romero',
  'Toumi',
  'Petit',
  'Ziani',
  'Navarro',
];
