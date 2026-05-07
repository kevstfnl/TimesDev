import type { Category, FilterRange, Session } from '../types'

export interface RangeBounds {
  from: number
  to: number
}

export interface DailyBucket extends Record<Category, number> {
  label: string
}

const categories: Category[] = ['code', 'web', 'communication', 'inactive', 'other']

export function getRange(filter: FilterRange, now = new Date()): RangeBounds {
  const start = new Date(now)
  start.setHours(0, 0, 0, 0)

  if (filter === 'today' || filter === 'custom') {
    return { from: start.getTime(), to: start.getTime() + 86_400_000 - 1 }
  }

  const days = filter === '7d' ? 7 : 30
  start.setDate(start.getDate() - (days - 1))
  return { from: start.getTime(), to: now.getTime() }
}

export function buildDailyBuckets(sessions: Session[]): DailyBucket[] {
  const buckets = new Map<string, DailyBucket>()

  for (const session of sessions) {
    const endedAt = session.ended_at ?? Date.now()
    let segmentStart = session.started_at

    while (segmentStart < endedAt) {
      const segmentDate = new Date(segmentStart)
      const day = formatLocalDay(segmentDate)
      const nextDay = new Date(segmentDate)
      nextDay.setHours(24, 0, 0, 0)
      const segmentEnd = Math.min(endedAt, nextDay.getTime())
      const bucket = buckets.get(day) ?? createBucket(day)
      bucket[session.category] += Math.max(0, segmentEnd - segmentStart)
      buckets.set(day, bucket)
      segmentStart = segmentEnd
    }
  }

  return [...buckets.values()].sort((a, b) => a.label.localeCompare(b.label))
}

function formatLocalDay(date: Date): string {
  const year = date.getFullYear()
  const month = String(date.getMonth() + 1).padStart(2, '0')
  const day = String(date.getDate()).padStart(2, '0')
  return `${year}-${month}-${day}`
}

function createBucket(label: string): DailyBucket {
  return categories.reduce<DailyBucket>((bucket, category) => {
    bucket[category] = 0
    return bucket
  }, { label, code: 0, web: 0, communication: 0, inactive: 0, other: 0 })
}
