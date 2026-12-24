import { Busy, ErrorBox } from './Shell'
import { useCurrentPageData, wikiLink } from '../lib/currentPageData'
import { forwardArrow, useI18n } from '../lib/i18n'
import type { PageLogs } from '../types/api'

/** Log entries about the review's current page, like AWB's Logs tab. */
export function LogsPanel({ projectId, jobId, title, revisionId }: { projectId: string; jobId: string; title: string; revisionId: number }) {
  const { t, locale } = useI18n()
  const logs = useCurrentPageData<PageLogs>(projectId, jobId, 'logs', `${title}:${revisionId}`)
  if (!logs) return <Busy />
  if (logs.error || !logs.data) return <ErrorBox message={logs.error ?? ''} />
  const { index_url: indexUrl, entries, more } = logs.data
  const page = logs.data.title
  const intro = entries.length === 0 ? t('findsmith-project-logs-none', page) : more ? t('findsmith-project-logs-first', entries.length, page) : t('findsmith-project-logs-count', entries.length, page)
  const dates = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' })
  const hidden = <span className="hidden-field">{t('findsmith-project-history-hidden')}</span>
  return <div className="logs-panel">
    <p>{intro} <a href={wikiLink(indexUrl, { title: 'Special:Log', page })} target="_blank" rel="noreferrer">{t('findsmith-project-logs-full')}</a></p>
    {entries.length > 0 && <table className="history-table">
      <thead><tr><th>{t('findsmith-project-history-date')}</th><th>{t('findsmith-project-logs-log')}</th><th>{t('findsmith-project-history-user')}</th><th>{t('findsmith-project-logs-action')}</th><th>{t('findsmith-project-history-summary')}</th></tr></thead>
      <tbody>{entries.map(entry => <tr key={entry.log_id}>
        <td><a href={wikiLink(indexUrl, { title: `Special:Redirect/logid/${entry.log_id}` })} target="_blank" rel="noreferrer"><time dateTime={entry.timestamp}>{dates.format(new Date(entry.timestamp))}</time></a></td>
        <td><a href={wikiLink(indexUrl, { title: 'Special:Log', type: entry.log_type, page })} target="_blank" rel="noreferrer">{entry.log_name}</a></td>
        <td>{entry.user === null ? hidden : <a href={wikiLink(indexUrl, { title: `Special:Contributions/${entry.user}` })} target="_blank" rel="noreferrer"><bdi>{entry.user}</bdi></a>}</td>
        <td><code>{entry.action ?? ''}</code>{entry.target_title !== null && <> {forwardArrow()} <a href={wikiLink(indexUrl, { title: entry.target_title })} target="_blank" rel="noreferrer"><bdi>{entry.target_title}</bdi></a></>}</td>
        <td>{entry.comment === null ? hidden : <bdi>{entry.comment}</bdi>}</td>
      </tr>)}</tbody>
    </table>}
  </div>
}
