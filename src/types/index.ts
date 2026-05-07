export type Category = 'code' | 'web' | 'communication' | 'inactive' | 'other'

export interface Session {
  id: number
  app_name: string
  category: Category
  started_at: number
  ended_at: number | null
}

export interface DaySummary {
  date: string
  total_ms: number
  by_category: Record<Category, number>
}

export type FilterRange = 'today' | '7d' | '30d' | 'custom'
