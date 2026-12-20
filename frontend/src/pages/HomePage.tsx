import { useEffect, useState } from 'react'
import { getJson } from '../lib/api'
import type { Session } from '../types/api'
import { Shell } from '../components/Shell'
import { useI18n } from '../lib/i18n'

export function HomePage() {
  const { t } = useI18n()
  const [session, setSession] = useState<Session | null>(null)
  const [error, setError] = useState('')
  useEffect(() => { getJson<Session>('/api/session').then(setSession).catch(error => setError(error.message)) }, [])
  return <Shell title={t('findsmith-app-title')} authenticated={Boolean(session?.username)}>
    <main className="home">
      <section className="welcome panel">
        <h1>{t('findsmith-home-title')}</h1>
        <p className="lead">{t('findsmith-home-lead')}</p>
        <div className="notice">{t('findsmith-home-responsibility')}</div>
        <p><a href="https://translatewiki.net/w/i.php?title=Special:Translate&group=findsmith" target="_blank" rel="noreferrer">Help translate</a></p>
        <p>{t('findsmith-home-report-bug')} <a href="https://phabricator.wikimedia.org/tag/tool-findsmith/" target="_blank" rel="noreferrer">Phabricator</a> · <a href="https://en.wikipedia.org/wiki/Special:EmailUser/RLuts" target="_blank" rel="noreferrer">{t('findsmith-home-email-developer')}</a></p>
      </section>
      <section className="login panel">
        <h2>{t('findsmith-home-account')}</h2>
        {error && <p className="error">{error}</p>}
        {!session ? <p>{t('findsmith-home-checking-session')}</p> : session.username ? <>
          <p className="online">● {t('findsmith-signed-in-as', session.username)}</p>
          <a className="button primary" href="/workspace">{t('findsmith-home-open-workspace')}</a>
          {session.can_logout && <a className="button" href="/oauth/logout">{t('findsmith-home-logout')}</a>}
        </> : <>
          <p>{t('findsmith-home-login-description')}</p>
          <a className="button primary" href="/oauth/login">{t('findsmith-home-login')}</a>
        </>}
      </section>
    </main>
  </Shell>
}
