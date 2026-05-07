import type { ChartOptions } from 'chart.js'

import type { Category } from '../types'
import { colors } from './colors'

export const categories: Category[] = ['code', 'web', 'communication', 'inactive', 'other']

export const categoryLabels: Record<Category, string> = {
  code: 'Code',
  web: 'Web',
  communication: 'Communication',
  inactive: 'Inactif',
  other: 'Autre',
}

export const categoryColors: Record<Category, string> = colors.category

export const chartOptions: ChartOptions<'bar'> = {
  responsive: true,
  maintainAspectRatio: false,
  plugins: {
    legend: { labels: { color: colors.secondary } },
    tooltip: {
      callbacks: {
        label: (context) => `${context.dataset.label}: ${Math.round(Number(context.raw) / 60000)} min`,
      },
    },
  },
  scales: {
    x: { stacked: true, ticks: { color: colors.secondary }, grid: { color: colors.border } },
    y: {
      stacked: true,
      ticks: {
        color: colors.secondary,
        callback: (value) => `${Math.round(Number(value) / 3_600_000)}h`,
      },
      grid: { color: colors.border },
    },
  },
}
