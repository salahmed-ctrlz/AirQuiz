import type { Issue } from '@shared/api/types/Issue';
import type { SessionSettings } from '@shared/api/types/SessionSettings';
import { Field } from '@shared/ui/Field';
import { t } from '../../i18n';
import { issueAt } from '../editor/issues';
import { JoinFields } from './JoinFields';

interface Props {
  value: SessionSettings;
  onChange: (value: SessionSettings) => void;
  issues: Issue[];
  /** `settings.` in a create request, `session_defaults.` in the app settings. */
  path: string;
  /** Unknown when editing the defaults, which belong to no quiz. */
  questionCount?: number;
}

const whole = (text: string) => {
  const n = Math.round(Number(text));
  return text.trim() === '' || !Number.isFinite(n) || n < 1 ? null : n;
};

export function SettingsForm({ value, onChange, issues, path, questionCount }: Props) {
  const set = (change: Partial<SessionSettings>) => onChange({ ...value, ...change });
  const error = (name: string) => issueAt(issues, `${path}${name}`);
  const exam = value.mode === 'exam';

  const check = (key: keyof SessionSettings, label: string, hint?: string) => (
    <label class="check">
      <input
        type="checkbox"
        checked={value[key] as boolean}
        onChange={(e) => set({ [key]: e.currentTarget.checked })}
      />
      <span>
        {label}
        {hint && <small>{hint}</small>}
      </span>
    </label>
  );

  const number = (
    name: 'duration_minutes' | 'questions_per_participant' | 'pass_percent',
    label: string,
    hint: string,
  ) => (
    <Field label={label} hint={hint} error={error(name)}>
      {(ids) => (
        <input
          {...ids}
          class="input input--short figures"
          type="number"
          inputMode="numeric"
          min={1}
          value={value[name] ?? ''}
          onInput={(e) => set({ [name]: whole(e.currentTarget.value) })}
        />
      )}
    </Field>
  );

  const fixed = (name: 'capacity' | 'live_seconds', label: string, min: number) => (
    <Field label={label} error={error(name)}>
      {(ids) => (
        <input
          {...ids}
          class="input input--short figures"
          type="number"
          inputMode="numeric"
          min={min}
          value={value[name]}
          onInput={(e) => {
            const n = whole(e.currentTarget.value);
            if (n !== null) set({ [name]: n });
          }}
        />
      )}
    </Field>
  );

  return (
    <div class="stack settings-form">
      <fieldset class="modes">
        <legend>{t('new.mode')}</legend>
        {(['exam', 'live'] as const).map((mode) => (
          <label key={mode} class="mode">
            <input
              type="radio"
              name={`${path}mode`}
              checked={value.mode === mode}
              onChange={() => set({ mode })}
            />
            <span>
              <strong>{t(`new.${mode}`)}</strong>
              <small>{t(`new.${mode}Hint`)}</small>
            </span>
          </label>
        ))}
      </fieldset>

      {exam ? (
        <div class="fields-pair">
          {number('duration_minutes', t('form.duration'), t('form.durationHint'))}
          {number(
            'questions_per_participant',
            t('form.perPerson'),
            questionCount
              ? t('form.perPersonHint', { count: questionCount })
              : t('form.perPersonHintPlain'),
          )}
        </div>
      ) : (
        <div class="stack">
          {fixed('live_seconds', t('form.liveSeconds'), 5)}
          {check('live_speed_bonus', t('form.speed'))}
        </div>
      )}

      {/* Live mode keeps the quiz order, so the letters match the projector. */}
      {value.mode === 'exam' && (
        <div>
          {check('shuffle_questions', t('form.shuffleQuestions'))}
          {check('shuffle_options', t('form.shuffleOptions'))}
        </div>
      )}

      <JoinFields
        fields={value.join_fields}
        onChange={(join_fields) => set({ join_fields })}
        issues={issues}
        path={`${path}join_fields`}
      />

      {number('pass_percent', t('form.pass'), t('form.passHint'))}

      <Field label={t('form.rejoin')}>
        {(ids) => (
          <select
            {...ids}
            class="input input--medium"
            value={value.rejoin}
            onChange={(e) => set({ rejoin: e.currentTarget.value as SessionSettings['rejoin'] })}
          >
            <option value="approve">{t('form.rejoin.approve')}</option>
            <option value="automatic">{t('form.rejoin.automatic')}</option>
          </select>
        )}
      </Field>

      <fieldset class="plain">
        <legend>{t('form.results')}</legend>
        {check('auto_release', t('form.autoRelease'))}
        {check('release_answers', t('form.releaseAnswers'))}
      </fieldset>

      <details>
        <summary>{t('form.advanced')}</summary>
        <div class="stack">
          {fixed('capacity', t('form.capacity'), 1)}
          <div>
            {check('allow_late_join', t('form.lateJoin'))}
            {exam && check('allow_back', t('form.allowBack'))}
            {check('track_focus', t('form.trackFocus'), t('form.trackFocusHint'))}
          </div>
        </div>
      </details>
    </div>
  );
}
