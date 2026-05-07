import { useEffect, useState } from 'react'

import { categoryColors, categoryLabels } from '../lib/chartConfig'
import { formatDuration, formatStartTime } from '../lib/format'
import { useCurrentSession } from '../hooks/useCurrentSession'
import { useSessionStore } from '../store/useSessionStore'

function CurrentSession() {
  useCurrentSession()
  const [now, setNow] = useState(() => Date.now())
  const session = useSessionStore((state) => state.currentSession)
  const error = useSessionStore((state) => state.currentSessionError)

  useEffect(() => {
    const intervalId = window.setInterval(() => setNow(Date.now()), 1000)
    return () => window.clearInterval(intervalId)
  }, [])

  if (error) {
    return <section className="rounded-[28px] bg-surface p-6 text-sm text-secondary">{error}</section>
  }

  if (!session) {
    return <section className="rounded-[28px] bg-surface p-6 text-secondary">En attente d'activite...</section>
  }

  return (
    <section className="rounded-[28px] bg-surface p-6">
      <div className="mb-6 flex items-center justify-between gap-3">
        <p className="text-sm text-secondary">Session actuelle</p>
        <span
          className="rounded-full px-3 py-1 text-xs font-medium text-background"
          style={{ backgroundColor: categoryColors[session.category] }}
        >
          {categoryLabels[session.category]}
        </span>
      </div>
      <h2 className="text-3xl font-semibold tracking-[-0.03em]">{session.app_name}</h2>
      <div className="mt-5 flex flex-wrap gap-4 text-sm text-secondary">
        <span className="font-mono text-primary">{formatDuration(now - session.started_at)}</span>
        <span>Depuis {formatStartTime(session.started_at)}</span>
      </div>
    </section>
  )
}

export default CurrentSession
