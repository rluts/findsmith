import { useState } from 'react'
import { useI18n, type LanguageOption } from '../lib/i18n'
import logoUrl from '../assets/logo.svg'

// Names of languages that Intl.DisplayNames does not know.
const languageNames: Record<string, string> = { skr: 'سرائیکی', 'skr-arab': 'سرائیکی' }

function languageName({ code, locale }: LanguageOption): string {
  if (languageNames[code]) return languageNames[code]
  // Intl rejects private-use subtags such as de-x-formal, so name the base language.
  const [base, privateUse] = locale.split('-x-')
  try {
    const name = new Intl.DisplayNames([base], { type: 'language' }).of(base) ?? code
    return privateUse ? `${name} (${privateUse})` : name
  } catch {
    return code
  }
}

export function Shell({ children, title, subtitle, authenticated = true }: { children: React.ReactNode; title?: string; subtitle?: string; authenticated?: boolean }) {
  const { t, language, languages, setLanguage, version } = useI18n()
  const [languageError, setLanguageError] = useState('')
  return <div className="app-shell">
    <header className="titlebar"><img className="app-icon" src={logoUrl} alt="" width="22" height="22" /><strong className="app-name">FindSmith</strong>{title && <span className="window-title">{title}</span>}</header>
    <nav className="menubar" aria-label={t('findsmith-nav-main-menu')}>
      <a href="/">{t('findsmith-nav-home')}</a>{authenticated ? <><a href="/workspace">{t('findsmith-nav-projects')}</a><a href="/add-wiki">{t('findsmith-nav-add-wiki')}</a></> : <><span className="inactive" aria-disabled="true">{t('findsmith-nav-projects')}</span><span className="inactive" aria-disabled="true">{t('findsmith-nav-add-wiki')}</span></>}<a href="https://en.wikipedia.org/wiki/Wikipedia:Tools/FindSmith" target="_blank" rel="noreferrer">{t('findsmith-nav-help')}</a>
    </nav>
    {subtitle && <div className="contextbar">{subtitle}</div>}
    {children}
    <footer className="statusbar"><span>{version ? `FindSmith v${version}` : 'FindSmith'} · <a href="https://gitlab.wikimedia.org/toolforge-repos/findsmith/-/blob/main/CHANGELOG.md" target="_blank" rel="noreferrer">{t('findsmith-footer-changelog')}</a></span><label className="language-choice">{t('findsmith-language-label')} <select value={language} onChange={event => { setLanguageError(''); void setLanguage(event.target.value).catch(error => setLanguageError(error instanceof Error ? error.message : String(error))) }}>{languages.map(option => <option key={option.code} value={option.code} lang={option.locale}>{languageName(option)}</option>)}</select></label>{languageError && <span role="alert">{languageError}</span>}<span>{t('findsmith-footer-license')} <a href="https://www.gnu.org/licenses/gpl-3.0.txt" target="_blank" rel="noreferrer">GPL-3.0-or-later</a></span></footer>
  </div>
}

export function Busy({ label = 'Loading…' }: { label?: string }) {
  const { t } = useI18n()
  return <div className="center panel">{label === 'Loading…' ? t('findsmith-loading') : label}</div>
}

export function ErrorBox({ message }: { message: string }) {
  return <div className="error-box" role="alert">{message}</div>
}
