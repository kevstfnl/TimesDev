import { categoryColors, categoryLabels } from '../lib/chartConfig'
import { formatDuration } from '../lib/format'
import { useSessionStore } from '../store/useSessionStore'

function RecentEntries() {
  const sessions = useSessionStore((state) => state.sessions)
  const recentSessions = [...sessions].sort((a, b) => b.started_at - a.started_at).slice(0, 10)

  return (
    <div className="mt-6">
      <h3 className="mb-3 text-sm font-medium text-secondary">Sessions recentes</h3>
      {recentSessions.length > 0 ? (
        <div className="divide-y divide-border overflow-hidden rounded-[16px] border border-border">
          {recentSessions.map((session) => {
            const endedAt = session.ended_at ?? Date.now()
            return (
              <div key={session.id} className="flex items-center justify-between gap-3 bg-surface-elevated p-4">
                <div>
                  <p className="font-medium">{session.app_name}</p>
                  <span
                    className="mt-2 inline-flex rounded-full px-3 py-1 text-xs text-background"
                    style={{ backgroundColor: categoryColors[session.category] }}
                  >
                    {categoryLabels[session.category]}
                  </span>
                </div>
                <span className="font-mono text-sm text-secondary">
                  {formatDuration(endedAt - session.started_at)}
                </span>
              </div>
            )
          })}
        </div>
      ) : (
        <p className="rounded-[16px] border border-border bg-surface-elevated p-4 text-sm text-secondary">
          Aucune session recente.
        </p>
      )}
    </div>
  )
}

export default RecentEntries
