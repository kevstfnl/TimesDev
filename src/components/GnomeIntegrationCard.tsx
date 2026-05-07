import { useGnomeIntegration } from '../hooks/useGnomeIntegration'

function GnomeIntegrationCard() {
  const { status, isLoading, error, install } = useGnomeIntegration()

  if (!status || !status.is_gnome || !status.is_wayland || status.is_available) {
    return null
  }

  return (
    <section className="rounded-[28px] border border-border bg-surface p-6">
      <p className="font-mono text-xs uppercase tracking-[0.2em] text-secondary">GNOME Wayland</p>
      <h2 className="mt-2 text-lg font-semibold">Integration GNOME requise</h2>
      <p className="mt-3 text-sm text-secondary">
        TimesDev a besoin d'une extension locale pour lire l'application active sous GNOME Wayland.
      </p>
      <p className="mt-3 text-sm text-secondary">{error ?? status.message}</p>
      <button
        type="button"
        onClick={() => void install()}
        disabled={isLoading}
        className="mt-5 rounded-[20px] bg-primary px-4 py-2 text-sm font-medium text-background disabled:opacity-60"
      >
        {isLoading ? 'Verification...' : "Installer l'integration GNOME"}
      </button>
    </section>
  )
}

export default GnomeIntegrationCard
