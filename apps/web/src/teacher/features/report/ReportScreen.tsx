import type { SessionReport } from '@shared/api/types/SessionReport';
import { IconBack } from '@shared/ui/icons';
import { useState } from 'preact/hooks';
import { api } from '../../app/api';
import { formatDateTime } from '../../app/format';
import { Loaded, PageHead } from '../../app/Page';
import { paths } from '../../app/routes';
import { useLoad } from '../../app/useLoad';
import { t } from '../../i18n';
import { Analysis } from './Analysis';
import { Marking } from './Marking';
import { People } from './People';
import { applyGrade } from './queue';
import { Summary } from './Summary';
import '../run/run.css';
import './report.css';

type Tab = 'summary' | 'questions' | 'people' | 'marking';

function Body(props: { report: SessionReport; change: (report: SessionReport) => void }) {
  const { report } = props;
  const [tab, setTab] = useState<Tab>('summary');
  const pending = report.summary.pending;
  const tabs: Tab[] = ['summary', 'questions', 'people'];
  if (pending > 0 || tab === 'marking') tabs.push('marking');

  if (report.summary.participants === 0) return <p class="status-line">{t('report.empty')}</p>;

  // Every section is in the page so printing gets all of them.
  const section = (name: Tab, content: preact.ComponentChildren) => (
    <section class="report__section" data-active={tab === name} id={`report-${name}`}>
      <h2 class="report__print-title">{t(`report.tab.${name}`, { count: pending })}</h2>
      {content}
    </section>
  );

  return (
    <>
      <div class="tabs" role="tablist">
        {tabs.map((name) => (
          <button
            key={name}
            type="button"
            role="tab"
            aria-selected={tab === name}
            aria-controls={`report-${name}`}
            onClick={() => setTab(name)}
          >
            {t(`report.tab.${name}`, { count: pending })}
          </button>
        ))}
      </div>
      {section('summary', <Summary report={report} />)}
      {section('questions', <Analysis questions={report.questions} />)}
      {section('people', <People report={report} />)}
      {tab === 'marking' &&
        section(
          'marking',
          <Marking
            report={report}
            onMarked={(response) => props.change(applyGrade(report, response))}
          />,
        )}
    </>
  );
}

export default function ReportScreen({ id }: { id: string }) {
  const load = useLoad(() => api.report(id), id);
  return (
    <div class="report">
      <a class="back" href={paths.session(id)}>
        <IconBack />
        {t('common.back')}
      </a>
      <Loaded load={load}>
        {(report) => (
          <>
            <PageHead title={report.session.title}>
              <a class="btn" href={api.sessionExportUrl(id, 'csv')} download>
                {t('report.csv')}
              </a>
              <a class="btn" href={api.sessionExportUrl(id, 'xlsx')} download>
                {t('report.xlsx')}
              </a>
              {/* The desktop window on macOS cannot print, so the page is also a file. */}
              <a class="btn" href={api.sessionExportUrl(id, 'html')} download>
                {t('run.export.html')}
              </a>
              <button type="button" class="btn" onClick={() => print()}>
                {t('report.print')}
              </button>
            </PageHead>
            <p class="muted report__meta">
              {report.organisation && (
                <>
                  <bdi>{report.organisation}</bdi>.{' '}
                </>
              )}
              <bdi>{formatDateTime(report.session.started_at ?? report.session.created_at)}</bdi>
            </p>
            <Body report={report} change={(next) => load.mutate(() => next)} />
          </>
        )}
      </Loaded>
    </div>
  );
}
