import { create } from 'zustand'

import type { FilterRange, Session } from '../types'

interface SessionState {
  currentSession: Session | null
  sessions: Session[]
  filter: FilterRange
  isCurrentSessionLoading: boolean
  isHistoryLoading: boolean
  currentSessionError: string | null
  historyError: string | null
  setCurrentSession: (session: Session | null) => void
  setSessions: (sessions: Session[]) => void
  setFilter: (filter: FilterRange) => void
  setCurrentSessionLoading: (isLoading: boolean) => void
  setHistoryLoading: (isLoading: boolean) => void
  setCurrentSessionError: (error: string | null) => void
  setHistoryError: (error: string | null) => void
}

export const useSessionStore = create<SessionState>()((set) => ({
  currentSession: null,
  sessions: [],
  filter: 'today',
  isCurrentSessionLoading: false,
  isHistoryLoading: false,
  currentSessionError: null,
  historyError: null,
  setCurrentSession: (session) => set({ currentSession: session }),
  setSessions: (sessions) => set({ sessions }),
  setFilter: (filter) => set({ filter }),
  setCurrentSessionLoading: (isLoading) => set({ isCurrentSessionLoading: isLoading }),
  setHistoryLoading: (isLoading) => set({ isHistoryLoading: isLoading }),
  setCurrentSessionError: (error) => set({ currentSessionError: error }),
  setHistoryError: (error) => set({ historyError: error }),
}))
