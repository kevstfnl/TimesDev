import { describe, expect, it } from 'vitest'

import type { Category } from '../../src/types'

function classifyApp(appName: string | null): Category {
  const normalized = appName?.trim().toLowerCase()

  if (!normalized) {
    return 'inactive'
  }

  for (const [category, patterns] of rules) {
    if (patterns.some((pattern) => normalized.includes(pattern))) {
      return category
    }
  }

  return 'other'
}

const rules: Array<[Category, string[]]> = [
  ['code', ['code', 'cursor', 'zed', 'intellij', 'webstorm', 'vim', 'neovim', 'terminal', 'iterm', 'warp', 'ghostty', 'xcode']],
  ['web', ['chrome', 'firefox', 'safari', 'arc', 'brave', 'edge', 'zen']],
  ['communication', ['slack', 'discord', 'teams', 'zoom', 'mail', 'outlook', 'messages', 'telegram', 'signal']],
]

describe('classifier parity rules', () => {
  it('classifies inactive input', () => {
    expect(classifyApp(null)).toBe('inactive')
    expect(classifyApp('   ')).toBe('inactive')
  })

  it('classifies code, web, and communication patterns case-insensitively', () => {
    expect(classifyApp('Visual Studio Code')).toBe('code')
    expect(classifyApp('Google Chrome')).toBe('web')
    expect(classifyApp('Slack')).toBe('communication')
  })

  it('uses priority order before falling back to other', () => {
    expect(classifyApp('Code - Chrome docs')).toBe('code')
    expect(classifyApp('Figma')).toBe('other')
  })
})
