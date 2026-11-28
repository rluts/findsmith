import { useEffect, useState } from 'react'
import { ApiError, getJson } from './api'

/**
 * Loads data about the review's current page from a read-only endpoint such as
 * `history`. `key` identifies the page and revision; a new key loads the data again.
 */
export function useCurrentPageData<T>(projectId: string, jobId: string, endpoint: string, key: string): { data?: T; error?: string } | null {
  const [result, setResult] = useState<{ key: string; data?: T; error?: string } | null>(null)
  useEffect(() => {
    let active = true
    getJson<T>(`/api/projects/${encodeURIComponent(projectId)}/jobs/${encodeURIComponent(jobId)}/${endpoint}`)
      .then(data => { if (active) setResult({ key, data }) })
      .catch((error: unknown) => { if (active) setResult({ key, error: error instanceof ApiError ? error.message : String(error) }) })
    return () => { active = false }
  }, [projectId, jobId, endpoint, key])
  return result && result.key === key ? result : null
}

/** A link to the wiki's `index.php` with the given query parameters. */
export const wikiLink = (indexUrl: string, params: Record<string, string>) => `${indexUrl}?${new URLSearchParams(params)}`
