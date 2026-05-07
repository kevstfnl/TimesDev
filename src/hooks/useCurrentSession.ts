import { invoke } from '@tauri-apps/api/core'
import { useEffect } from 'react'

import { useSessionStore } from '../store/useSessionStore'
import type { Session } from '../types'

const POLL_INTERVAL_MS = 5_000

export function useCurrentSession(): void {
  const setCurrentSession = useSessionStore((state) => state.setCurrentSession)
  const setCurrentSessionLoading = useSessionStore((state) => state.setCurrentSessionLoading)
  const setCurrentSessionError = useSessionStore((state) => state.setCurrentSessionError)

  useEffect(() => {
    let ignore = false

    async function fetchCurrentSession(): Promise<void> {
      setCurrentSessionLoading(true)

      try {
        const session = await invoke<Session | null>('get_current_session')

        if (!ignore) {
          setCurrentSession(session)
          setCurrentSessionError(null)
        }
      } catch (error) {
        if (!ignore) {
          setCurrentSessionError(error instanceof Error ? error.message : String(error))
        }
      } finally {
        if (!ignore) {
          setCurrentSessionLoading(false)
        }
      }
    }

    void fetchCurrentSession()

    const intervalId = window.setInterval(() => {
      void fetchCurrentSession()
    }, POLL_INTERVAL_MS)

    return () => {
      ignore = true
      window.clearInterval(intervalId)
    }
  }, [setCurrentSession, setCurrentSessionError, setCurrentSessionLoading])
}
