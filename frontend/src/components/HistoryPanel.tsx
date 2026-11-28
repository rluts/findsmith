import { useEffect, useState } from 'react'
import { Busy, ErrorBox } from './Shell'
import { ApiError, getJson } from '../lib/api'
import { useI18n } from '../lib/i18n'
import type { PageHistory } from '../types/api'

const link = (indexUrl: string, params: Record<string, string>) => `${indexUrl}?${new URLSearchParams(params)}`

/** Recent revisions of the review's current page, like AWB's History tab. */
export function HistoryPanel({ projectId, jobId, title, revisionId }: { projectId: string; jobId: string; title: string; revisionId: number }) {
  const { t, locale } = useI18n()
  const [history, setHistory] = useState<{ key: string; data?: PageHistory; error?: string } | null>(null)
  // A new revision after a save, or the next page, loads the history again.
  const key = `${title}:${revisionId}`
  useEffect(() => {
    let active = true
    getJson<PageHistory>(`/api/projects/${encodeURIComponent(projectId)}/jobs/${encodeURIComponent(jobId)}/history`)
      .then(data => { if (active) setHistory({ key, data }) })
      .catch((error: unknown) => { if (active) setHistory({ key, error: error instanceof ApiError ? error.message : String(error) }) })
    return () => { active = false }
  }, [projectId, jobId, key])
  if (!history || history.key !== key) return <Busy />
  if (history.error || !history.data) return <ErrorBox message={history.error ?? ''} />
  const { index_url: indexUrl, revisions } = history.data
  const dates = new Intl.DateTimeFormat(locale, { dateStyle: 'medium', timeStyle: 'short' })
  const sizes = new Intl.NumberFormat(locale, { signDisplay: 'exceptZero' })
  return <div className="history-panel">
    <p>{t('findsmith-project-history-latest', revisions.length, history.data.title)} <a href={link(indexUrl, { title: history.data.title, action: 'history' })} target="_blank" rel="noreferrer">{t('findsmith-project-history-full')}</a></p>
    <table className="history-table">
      <thead><tr><th>{t('findsmith-project-history-date')}</th><th>{t('findsmith-project-history-user')}</th><th>{t('findsmith-project-history-size')}</th><th>{t('findsmith-project-history-summary')}</th></tr></thead>
      <tbody>{revisions.map(revision => <tr key={revision.revision_id}>
        <td><a href={link(indexUrl, { diff: String(revision.revision_id) })} target="_blank" rel="noreferrer"><time dateTime={revision.timestamp}>{dates.format(new Date(revision.timestamp))}</time></a></td>
        <td>{revision.user === null ? <span className="hidden-field">{t('findsmith-project-history-hidden')}</span> : <a href={link(indexUrl, { title: `Special:Contributions/${revision.user}` })} target="_blank" rel="noreferrer"><bdi>{revision.user}</bdi></a>}</td>
        <td className={revision.size_change === null ? '' : revision.size_change > 0 ? 'size-added' : revision.size_change < 0 ? 'size-removed' : ''}>{revision.size_change === null ? '' : sizes.format(revision.size_change)}</td>
        <td>{revision.minor && <abbr className="minor-edit">{t('findsmith-project-history-minor')}</abbr>}{revision.comment === null ? <span className="hidden-field">{t('findsmith-project-history-hidden')}</span> : <bdi>{revision.comment}</bdi>}</td>
      </tr>)}</tbody>
    </table>
  </div>
}
