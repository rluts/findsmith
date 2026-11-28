import { Busy, ErrorBox } from './Shell'
import { useCurrentPageData, wikiLink } from '../lib/currentPageData'
import { useI18n } from '../lib/i18n'
import type { PageBacklinks } from '../types/api'

/** Pages that link to the review's current page, like AWB's What links here tab. */
export function BacklinksPanel({ projectId, jobId, title, revisionId }: { projectId: string; jobId: string; title: string; revisionId: number }) {
  const { t } = useI18n()
  const backlinks = useCurrentPageData<PageBacklinks>(projectId, jobId, 'backlinks', `${title}:${revisionId}`)
  if (!backlinks) return <Busy />
  if (backlinks.error || !backlinks.data) return <ErrorBox message={backlinks.error ?? ''} />
  const { index_url: indexUrl, pages, more } = backlinks.data
  const page = backlinks.data.title
  const intro = pages.length === 0 ? t('findsmith-project-backlinks-none', page) : more ? t('findsmith-project-backlinks-first', pages.length, page) : t('findsmith-project-backlinks-count', pages.length, page)
  return <div className="backlinks-panel">
    <p>{intro} <a href={wikiLink(indexUrl, { title: `Special:WhatLinksHere/${page}` })} target="_blank" rel="noreferrer">{t('findsmith-project-backlinks-full')}</a></p>
    {pages.length > 0 && <ul className="backlinks-list">{pages.map(link => <li key={link.title}>
      <a href={wikiLink(indexUrl, link.redirect ? { title: link.title, redirect: 'no' } : { title: link.title })} target="_blank" rel="noreferrer"><bdi>{link.title}</bdi></a>
      {link.redirect && <span className="redirect-marker"> {t('findsmith-project-backlinks-redirect')}</span>}
    </li>)}</ul>}
  </div>
}
