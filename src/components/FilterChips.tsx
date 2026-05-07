import { useSessionStore } from '../store/useSessionStore'
import type { FilterRange } from '../types'

const filters: Array<{ label: string; value: FilterRange }> = [
  { label: "Aujourd'hui", value: 'today' },
  { label: '7j', value: '7d' },
  { label: '30j', value: '30d' },
  { label: 'Custom', value: 'custom' },
]

function FilterChips() {
  const activeFilter = useSessionStore((state) => state.filter)
  const setFilter = useSessionStore((state) => state.setFilter)

  return (
    <div className="flex flex-wrap gap-2" aria-label="Filtres d'historique">
      {filters.map((filter) => {
        const isActive = filter.value === activeFilter
        return (
          <button
            type="button"
            key={filter.value}
            aria-pressed={isActive}
            onClick={() => setFilter(filter.value)}
            className={`rounded-full px-4 py-2 text-sm transition ${
              isActive ? 'bg-primary text-background' : 'bg-surface-elevated text-secondary hover:text-primary'
            }`}
          >
            {filter.label}
          </button>
        )
      })}
    </div>
  )
}

export default FilterChips
