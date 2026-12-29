import { IconBack } from '@shared/ui/icons';
import { Mark } from '@shared/ui/Mark';
import { auth } from '../../app/auth';
import { paths } from '../../app/routes';
import { t } from '../../i18n';
import './settings.css';

// The licence is quoted in its original language, which is the binding one.
const LICENCE = `MIT License

Copyright (c) 2026 Salah Eddine Medkour

Permission is hereby granted, free of charge, to any person obtaining a copy of this software and associated documentation files (the "Software"), to deal in the Software without restriction, including without limitation the rights to use, copy, modify, merge, publish, distribute, sublicense, and/or sell copies of the Software, and to permit persons to whom the Software is furnished to do so, subject to the following conditions:

The above copyright notice and this permission notice shall be included in all copies or substantial portions of the Software.

THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.`;

export default function About() {
  return (
    <div class="settings about stack">
      <a class="back" href={paths.settings()}>
        <IconBack />
        {t('nav.settings')}
      </a>
      <p class="wordmark">
        <Mark size={32} />
        AirQuiz
      </p>
      <h1>{t('about.title')}</h1>
      <p>{t('about.what')}</p>
      <p>
        {t('about.version', { version: auth.value?.version ?? '' })}
        <br />
        {t('about.author')}
        <br />
        {t('about.licence')}
      </p>
      <p class="muted">{t('about.fonts')}</p>
      <details>
        <summary>{t('about.licenceTitle')}</summary>
        <p class="licence" lang="en" dir="ltr">
          {LICENCE}
        </p>
      </details>
    </div>
  );
}
