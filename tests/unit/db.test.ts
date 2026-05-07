import { describe, expect, it } from 'vitest'
import { buildDailyBuckets, getRange } from '../../src/lib/history'
import type { Session } from '../../src/types'

const sessions: Session[] = [
  { id: 1, app_name: 'VS Code', category: 'code', started_at: new Date(2026, 4, 6, 9).getTime(), ended_at: new Date(2026, 4, 6, 10).getTime() },
  { id: 2, app_name: 'Chrome', category: 'web', started_at: new Date(2026, 4, 6, 10).getTime(), ended_at: new Date(2026, 4, 6, 10, 30).getTime() },
]

describe('history utilities', () => {
  it('calculates today range from a fixed local date', () => {
    const range = getRange('today', new Date(2026, 4, 6, 12))
    expect(range.from).toBe(new Date(2026, 4, 6, 0, 0, 0, 0).getTime())
    expect(range.to).toBe(new Date(2026, 4, 6, 23, 59, 59, 999).getTime())
  })

  it('builds category totals by day', () => {
    const buckets = buildDailyBuckets(sessions)
    expect(buckets).toHaveLength(1)
    expect(buckets[0].code).toBe(60 * 60 * 1000)
    expect(buckets[0].web).toBe(30 * 60 * 1000)
  })

  it('splits session durations across local midnight', () => {
    const buckets = buildDailyBuckets([
      {
        id: 3,
        app_name: 'Slack',
        category: 'communication',
        started_at: new Date(2026, 4, 6, 23, 30).getTime(),
        ended_at: new Date(2026, 4, 7, 0, 15).getTime(),
      },
    ])

    expect(buckets).toHaveLength(2)
    expect(buckets[0].label).toBe('2026-05-06')
    expect(buckets[0].communication).toBe(30 * 60 * 1000)
    expect(buckets[1].label).toBe('2026-05-07')
    expect(buckets[1].communication).toBe(15 * 60 * 1000)
  })
})
