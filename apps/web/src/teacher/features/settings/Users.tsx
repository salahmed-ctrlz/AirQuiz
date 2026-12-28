import type { User } from '@shared/api/types/User';
import { confirm } from '@shared/ui/Confirm';
import { Dialog } from '@shared/ui/Dialog';
import { Field } from '@shared/ui/Field';
import { IconMore } from '@shared/ui/icons';
import { Menu } from '@shared/ui/Menu';
import { toast } from '@shared/ui/Toast';
import { useState } from 'preact/hooks';
import { api } from '../../app/api';
import { auth } from '../../app/auth';
import { errorText } from '../../app/errors';
import { Loaded } from '../../app/Page';
import { useLoad } from '../../app/useLoad';
import { t } from '../../i18n';

type Editing = { kind: 'add' } | { kind: 'password'; user: User } | null;

function UserDialog(props: { editing: NonNullable<Editing>; done: () => void }) {
  const [form, setForm] = useState({
    display_name: '',
    username: '',
    password: '',
    role: 'teacher' as User['role'],
  });
  const adding = props.editing.kind === 'add';
  const submit = async (event: Event) => {
    event.preventDefault();
    try {
      if (props.editing.kind === 'add') await api.createUser(form);
      else await api.updateUser(props.editing.user.id, { password: form.password });
      props.done();
    } catch (error) {
      toast({ text: errorText(error), tone: 'error' });
    }
  };
  const text = (key: 'display_name' | 'username' | 'password', label: string) => (
    <Field label={label}>
      {(ids) => (
        <input
          {...ids}
          class="input"
          required
          type={(key === 'password' ? 'password' : 'text') as 'text'}
          autocomplete={key === 'password' ? 'new-password' : 'off'}
          value={form[key]}
          onInput={(e) => setForm({ ...form, [key]: e.currentTarget.value })}
        />
      )}
    </Field>
  );
  return (
    <Dialog
      title={adding ? t('users.add') : t('users.resetPassword')}
      closeLabel={t('common.close')}
      onClose={props.done}
    >
      <form class="stack" onSubmit={submit}>
        {adding && text('display_name', t('users.name'))}
        {adding && text('username', t('users.username'))}
        {text('password', t('auth.newPassword'))}
        {adding && (
          <Field label={t('users.role')}>
            {(ids) => (
              <select
                {...ids}
                class="input"
                value={form.role}
                onChange={(e) => setForm({ ...form, role: e.currentTarget.value as User['role'] })}
              >
                <option value="teacher">{t('users.teacher')}</option>
                <option value="admin">{t('users.admin')}</option>
              </select>
            )}
          </Field>
        )}
        <button type="submit" class="btn btn--primary">
          {t('common.save')}
        </button>
      </form>
    </Dialog>
  );
}

export function Users() {
  const load = useLoad(() => api.users(), 'users');
  const [editing, setEditing] = useState<Editing>(null);
  const me = auth.value?.user?.id;

  const run = async (action: () => Promise<unknown>) => {
    try {
      await action();
    } catch (error) {
      toast({ text: errorText(error), tone: 'error' });
    }
    load.reload();
  };
  const remove = async (user: User) => {
    const ok = await confirm({
      title: t('users.deleteTitle', { name: user.display_name }),
      body: t('users.deleteBody'),
      confirmLabel: t('users.delete'),
      cancelLabel: t('common.cancel'),
      closeLabel: t('common.close'),
      danger: true,
    });
    if (ok) await run(() => api.deleteUser(user.id));
  };

  return (
    <section class="settings__section">
      <h2>{t('users.title')}</h2>
      <Loaded load={load}>
        {(users) => (
          <table class="table">
            <thead>
              <tr>
                <th scope="col">{t('users.name')}</th>
                <th scope="col">{t('users.role')}</th>
                <th scope="col">
                  <span class="sr-only">{t('quizzes.col.actions')}</span>
                </th>
              </tr>
            </thead>
            <tbody>
              {users.map((user) => (
                <tr key={user.id}>
                  <td>
                    <strong dir="auto">{user.display_name}</strong>
                    <p class="muted hint-small" dir="ltr">
                      {user.username}
                    </p>
                  </td>
                  <td>
                    {t(user.role === 'admin' ? 'users.admin' : 'users.teacher')}
                    {user.disabled && `, ${t('users.disabled')}`}
                  </td>
                  <td class="actions">
                    <Menu
                      label={t('common.more', { name: user.display_name })}
                      items={[
                        {
                          label: t('users.resetPassword'),
                          run: () => setEditing({ kind: 'password', user }),
                        },
                        ...(user.id === me
                          ? []
                          : [
                              {
                                label: t(user.disabled ? 'users.enable' : 'users.disable'),
                                run: () =>
                                  run(() =>
                                    api.updateUser(user.id, { disabled: !user.disabled }),
                                  ),
                              },
                              {
                                label: t('users.delete'),
                                danger: true,
                                run: () => remove(user),
                              },
                            ]),
                      ]}
                    >
                      <IconMore />
                    </Menu>
                  </td>
                </tr>
              ))}
            </tbody>
          </table>
        )}
      </Loaded>
      <div>
        <button type="button" class="btn" onClick={() => setEditing({ kind: 'add' })}>
          {t('users.add')}
        </button>
      </div>
      {editing && (
        <UserDialog
          editing={editing}
          done={() => {
            setEditing(null);
            load.reload();
          }}
        />
      )}
    </section>
  );
}
