import { Bar } from 'react-chartjs-2'
import 'chart.js/auto'

import { categoryColors, categoryLabels, chartOptions, categories } from '../lib/chartConfig'
import { buildDailyBuckets } from '../lib/history'
import { useSessionStore } from '../store/useSessionStore'

function HistoryChart() {
  const sessions = useSessionStore((state) => state.sessions)
  const isLoading = useSessionStore((state) => state.isHistoryLoading)
  const error = useSessionStore((state) => state.historyError)
  const buckets = buildDailyBuckets(sessions)
  const data = {
    labels: buckets.map((bucket) => bucket.label),
    datasets: categories.map((category) => ({
      label: categoryLabels[category],
      data: buckets.map((bucket) => bucket[category]),
      backgroundColor: categoryColors[category],
      borderRadius: 6,
    })),
  }

  if (error) {
    return <p className="rounded-[16px] bg-surface-elevated p-4 text-sm text-secondary">{error}</p>
  }

  return (
    <div className="h-72 rounded-[16px] border border-border bg-surface-elevated p-4">
      {buckets.length > 0 ? (
        <Bar data={data} options={chartOptions} />
      ) : (
        <div className="flex h-full items-center justify-center text-sm text-secondary">
          {isLoading ? 'Chargement...' : 'Aucune activite sur cette periode.'}
        </div>
      )}
    </div>
  )
}

export default HistoryChart
