import { invoke } from '@tauri-apps/api/core'
import { useEffect } from 'react'

import { getRange } from '../lib/history'
import { useSessionStore } from '../store/useSessionStore'
import type { Session } from '../types'

export function useHistory(): void {
  const filter = useSessionStore((state) => state.filter)
  const setSessions = useSessionStore((state) => state.setSessions)
  const setHistoryLoading = useSessionStore((state) => state.setHistoryLoading)
  const setHistoryError = useSessionStore((state) => state.setHistoryError)

  useEffect(() => {
    let ignore = false
    const { from, to } = getRange(filter)

    async function fetchHistory(): Promise<void> {
      setHistoryLoading(true)

      try {
        const sessions = await invoke<Session[]>('get_sessions', { from, to })

        if (!ignore) {
          setSessions(sessions)
          setHistoryError(null)
        }
      } catch (error) {
        if (!ignore) {
          setHistoryError(error instanceof Error ? error.message : String(error))
        }
      } finally {
        if (!ignore) {
          setHistoryLoading(false)
        }
      }
    }

    void fetchHistory()

    return () => {
      ignore = true
    }
  }, [filter, setHistoryError, setHistoryLoading, setSessions])
}
