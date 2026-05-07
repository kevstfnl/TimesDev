import CurrentSession from './components/CurrentSession'
import FilterChips from './components/FilterChips'
import GnomeIntegrationCard from './components/GnomeIntegrationCard'
import HistoryChart from './components/HistoryChart'
import RecentEntries from './components/RecentEntries'
import { useHistory } from './hooks/useHistory'

function App() {
  useHistory()

  return (
    <main className="min-h-screen bg-background px-4 py-10 text-primary">
      <div className="mx-auto flex max-w-[860px] flex-col gap-6">
        <header>
          <p className="font-mono text-xs uppercase tracking-[0.2em] text-secondary">Local only</p>
          <h1 className="text-2xl font-semibold tracking-[-0.02em]">TimesDev</h1>
        </header>
        <GnomeIntegrationCard />
        <CurrentSession />
        <section className="rounded-[28px] bg-surface p-6">
          <div className="mb-5 flex flex-wrap items-center justify-between gap-3">
            <h2 className="text-base font-semibold">Historique</h2>
            <FilterChips />
          </div>
          <HistoryChart />
          <RecentEntries />
        </section>
      </div>
    </main>
  )
}

export default App
