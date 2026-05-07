import { invoke } from '@tauri-apps/api/core'
import { useCallback, useEffect, useRef, useState } from 'react'

import type { GnomeIntegrationStatus } from '../types/gnomeIntegration'

interface UseGnomeIntegrationResult {
  status: GnomeIntegrationStatus | null
  isLoading: boolean
  error: string | null
  install: () => Promise<void>
  refresh: () => Promise<void>
}

type GnomeIntegrationCommand = 'get_gnome_integration_status' | 'install_gnome_extension'

function getErrorMessage(error: unknown): string {
  return error instanceof Error ? error.message : String(error)
}

export function useGnomeIntegration(): UseGnomeIntegrationResult {
  const [status, setStatus] = useState<GnomeIntegrationStatus | null>(null)
  const [isLoading, setIsLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)
  const isMounted = useRef(true)
  const requestId = useRef(0)

  const runCommand = useCallback(async (command: GnomeIntegrationCommand): Promise<void> => {
    const currentRequestId = requestId.current + 1
    requestId.current = currentRequestId

    if (!isMounted.current) {
      return
    }

    setIsLoading(true)

    try {
      const nextStatus = await invoke<GnomeIntegrationStatus>(command)

      if (!isMounted.current || requestId.current !== currentRequestId) {
        return
      }

      setStatus(nextStatus)
      setError(null)
    } catch (caught) {
      if (!isMounted.current || requestId.current !== currentRequestId) {
        return
      }

      setError(getErrorMessage(caught))
    } finally {
      if (!isMounted.current || requestId.current !== currentRequestId) {
        return
      }

      setIsLoading(false)
    }
  }, [])

  const refresh = useCallback(async (): Promise<void> => {
    await runCommand('get_gnome_integration_status')
  }, [runCommand])

  const install = useCallback(async (): Promise<void> => {
    await runCommand('install_gnome_extension')
  }, [runCommand])

  useEffect(() => {
    isMounted.current = true
    void refresh()

    return () => {
      isMounted.current = false
    }
  }, [refresh])

  return { status, isLoading, error, install, refresh }
}
