# TimesDev Bootstrap Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the v1 TimesDev desktop app from the approved design: local Tauri tracker, SQLite sessions, read-only commands, and a React dashboard.

**Architecture:** Rust owns active-window tracking, classification, SQLite writes, migrations, and Tauri commands. React owns rendering, polling read-only commands, filter state, chart display, and empty/error states. Keep files focused, components under 80 lines, and shared behavior in hooks/store/lib modules to avoid props-drilling and duplication.

**Tech Stack:** Tauri v2, Rust, SQLite, React 18, TypeScript strict mode, Vite, Tailwind CSS v4, Zustand, Chart.js, Vitest, Playwright.

---

## File Structure

- Create `package.json`: scripts and JS dependencies.
- Create `index.html`, `vite.config.ts`, `tsconfig.json`, `tsconfig.node.json`: Vite/TS setup.
- Create `src/styles.css`: Tailwind v4 import and theme variables.
- Create `src/main.tsx`: React entry.
- Create `src/App.tsx`: page composition only.
- Create `src/types/index.ts`: `Category`, `Session`, `DaySummary`, `FilterRange`.
- Create `src/lib/colors.ts`: exact semantic colors from `AGENTS.md`.
- Create `src/lib/chartConfig.ts`: Chart.js category colors and options.
- Create `src/lib/format.ts`: shared duration/time/date formatting.
- Create `src/store/useSessionStore.ts`: typed Zustand filter/history state.
- Create `src/hooks/useCurrentSession.ts`: current session polling.
- Create `src/hooks/useHistory.ts`: filter period calculation and history loading.
- Create `src/components/FilterChips.tsx`: chip rendering from store.
- Create `src/components/HistoryChart.tsx`: stacked bar display.
- Create `src/components/CurrentSession.tsx`: current session card.
- Create `src/components/RecentEntries.tsx`: recent session list.
- Create `src-tauri/Cargo.toml`, `src-tauri/tauri.conf.json`, `src-tauri/build.rs`: Tauri setup.
- Create `src-tauri/src/main.rs`: app entry, state, commands, tracker startup.
- Create `src-tauri/src/classifier.rs`: pure classifier.
- Create `src-tauri/src/db.rs`: migration and query/write helpers.
- Create `src-tauri/src/tracker.rs`: polling loop and platform active-window detection.
- Create `src-tauri/src/commands.rs`: read-only Tauri command wrappers.
- Create `tests/unit/classifier.test.ts`: frontend parity tests for classifier rules.
- Create `tests/unit/db.test.ts`: frontend fixture tests for session aggregation helpers.
- Create `tests/integration/dashboard.spec.ts`: Playwright dashboard behavior test.
- Copy `docs/design/DESIGN.md` to root `DESIGN.md`.

## Task 1: Scaffold Project Configuration

**Files:**
- Create: `package.json`
- Create: `index.html`
- Create: `vite.config.ts`
- Create: `tsconfig.json`
- Create: `tsconfig.node.json`
- Create: `src/styles.css`
- Create: `src/main.tsx`
- Create: `src/App.tsx`
- Create: `DESIGN.md`

- [ ] **Step 1: Add package scripts and dependencies**

Create `package.json` with these scripts and dependencies:

```json
{
  "name": "timesdev",
  "version": "0.1.0",
  "private": true,
  "type": "module",
  "scripts": {
    "dev": "vite",
    "build": "tsc && vite build",
    "preview": "vite preview",
    "tauri": "tauri",
    "test": "vitest run",
    "test:e2e": "playwright test"
  },
  "dependencies": {
    "@tauri-apps/api": "latest",
    "@tailwindcss/vite": "latest",
    "chart.js": "latest",
    "react": "^18.3.1",
    "react-chartjs-2": "latest",
    "react-dom": "^18.3.1",
    "tailwindcss": "latest",
    "zustand": "latest"
  },
  "devDependencies": {
    "@playwright/test": "latest",
    "@tauri-apps/cli": "latest",
    "@types/react": "^18.3.18",
    "@types/react-dom": "^18.3.5",
    "@vitejs/plugin-react": "latest",
    "typescript": "latest",
    "vite": "latest",
    "vitest": "latest"
  }
}
```

- [ ] **Step 2: Add Vite and TypeScript config**

Create `vite.config.ts`:

```ts
import tailwindcss from '@tailwindcss/vite'
import react from '@vitejs/plugin-react'
import { defineConfig } from 'vite'

export default defineConfig({
  plugins: [react(), tailwindcss()],
  server: {
    port: 5173,
    strictPort: true,
  },
})
```

Create `tsconfig.json` with strict mode and no implicit `any`:

```json
{
  "compilerOptions": {
    "target": "ES2020",
    "useDefineForClassFields": true,
    "lib": ["DOM", "DOM.Iterable", "ES2020"],
    "allowJs": false,
    "skipLibCheck": true,
    "esModuleInterop": true,
    "allowSyntheticDefaultImports": true,
    "strict": true,
    "forceConsistentCasingInFileNames": true,
    "module": "ESNext",
    "moduleResolution": "Node",
    "resolveJsonModule": true,
    "isolatedModules": true,
    "noEmit": true,
    "jsx": "react-jsx"
  },
  "include": ["src", "tests", "vite.config.ts"],
  "references": [{ "path": "./tsconfig.node.json" }]
}
```

Create `tsconfig.node.json`:

```json
{
  "compilerOptions": {
    "composite": true,
    "module": "ESNext",
    "moduleResolution": "Node",
    "allowSyntheticDefaultImports": true
  },
  "include": ["vite.config.ts"]
}
```

- [ ] **Step 3: Add HTML and React entry**

Create `index.html`:

```html
<!doctype html>
<html lang="fr">
  <head>
    <meta charset="UTF-8" />
    <meta name="viewport" content="width=device-width, initial-scale=1.0" />
    <title>TimesDev</title>
  </head>
  <body>
    <div id="root"></div>
    <script type="module" src="/src/main.tsx"></script>
  </body>
</html>
```

Create `src/main.tsx`:

```tsx
import { StrictMode } from 'react'
import { createRoot } from 'react-dom/client'
import App from './App'
import './styles.css'

createRoot(document.getElementById('root') as HTMLElement).render(
  <StrictMode>
    <App />
  </StrictMode>,
)
```

Create a temporary `src/App.tsx`:

```tsx
export default function App() {
  return <main className="min-h-screen bg-background text-primary">TimesDev</main>
}
```

- [ ] **Step 4: Add Tailwind v4 theme variables**

Create `src/styles.css`:

```css
@import "tailwindcss";

@theme {
  --color-background: #0f0f0f;
  --color-surface: #1a1a1a;
  --color-surface-elevated: #242424;
  --color-border: #2e2e2e;
  --color-primary: #f0f0f0;
  --color-secondary: #888888;
  --color-code: #4ade80;
  --color-web: #60a5fa;
  --color-communication: #a78bfa;
  --color-inactive: #555555;
  --color-other: #facc15;
  --font-sans: Inter, ui-sans-serif, system-ui, sans-serif;
  --font-mono: "JetBrains Mono", ui-monospace, SFMono-Regular, monospace;
}

body {
  margin: 0;
  background: var(--color-background);
}
```

- [ ] **Step 5: Copy design file to root**

Copy `docs/design/DESIGN.md` to `DESIGN.md` unchanged.

- [ ] **Step 6: Install dependencies and verify build config**

Run: `pnpm install`

Run: `pnpm build`

Expected: TypeScript and Vite complete successfully.

## Task 2: Implement Shared Frontend Types And Utilities

**Files:**
- Create: `src/types/index.ts`
- Create: `src/lib/colors.ts`
- Create: `src/lib/format.ts`
- Create: `src/lib/history.ts`
- Create: `tests/unit/db.test.ts`

- [ ] **Step 1: Write utility tests first**

Create `tests/unit/db.test.ts`:

```ts
import { describe, expect, it } from 'vitest'
import { buildDailyBuckets, getRange } from '../../src/lib/history'
import type { Session } from '../../src/types'

const sessions: Session[] = [
  { id: 1, app_name: 'VS Code', category: 'code', started_at: Date.UTC(2026, 4, 6, 9), ended_at: Date.UTC(2026, 4, 6, 10) },
  { id: 2, app_name: 'Chrome', category: 'web', started_at: Date.UTC(2026, 4, 6, 10), ended_at: Date.UTC(2026, 4, 6, 10, 30) },
]

describe('history utilities', () => {
  it('calculates today range from a fixed date', () => {
    const range = getRange('today', new Date(Date.UTC(2026, 4, 6, 12)))
    expect(range.from).toBe(Date.UTC(2026, 4, 6, 0))
    expect(range.to).toBe(Date.UTC(2026, 4, 7, 0) - 1)
  })

  it('builds category totals by day', () => {
    const buckets = buildDailyBuckets(sessions)
    expect(buckets).toHaveLength(1)
    expect(buckets[0].code).toBe(60 * 60 * 1000)
    expect(buckets[0].web).toBe(30 * 60 * 1000)
  })
})
```

- [ ] **Step 2: Run tests to verify failure**

Run: `pnpm test tests/unit/db.test.ts`

Expected: FAIL because `src/lib/history.ts` does not exist.

- [ ] **Step 3: Add shared types and color tokens**

Create `src/types/index.ts`:

```ts
export type Category = 'code' | 'web' | 'communication' | 'inactive' | 'other'

export interface Session {
  id: number
  app_name: string
  category: Category
  started_at: number
  ended_at: number | null
}

export interface DaySummary {
  date: string
  total_ms: number
  by_category: Record<Category, number>
}

export type FilterRange = 'today' | '7d' | '30d' | 'custom'
```

Create `src/lib/colors.ts`:

```ts
export const colors = {
  background: '#0F0F0F',
  surface: '#1A1A1A',
  surfaceElevated: '#242424',
  border: '#2E2E2E',
  primary: '#F0F0F0',
  secondary: '#888888',
  category: {
    code: '#4ADE80',
    web: '#60A5FA',
    communication: '#A78BFA',
    inactive: '#555555',
    other: '#FACC15',
  },
} as const
```

- [ ] **Step 4: Add formatting and history utilities**

Create `src/lib/format.ts`:

```ts
export function formatDuration(ms: number): string {
  const totalSeconds = Math.max(0, Math.floor(ms / 1000))
  const hours = Math.floor(totalSeconds / 3600)
  const minutes = Math.floor((totalSeconds % 3600) / 60)
  const seconds = totalSeconds % 60
  return [hours, minutes, seconds].map((part) => String(part).padStart(2, '0')).join(':')
}

export function formatStartTime(timestamp: number): string {
  return new Intl.DateTimeFormat('fr-FR', { hour: '2-digit', minute: '2-digit' }).format(timestamp)
}
```

Create `src/lib/history.ts`:

```ts
import type { Category, FilterRange, Session } from '../types'

export interface RangeBounds {
  from: number
  to: number
}

export interface DailyBucket extends Record<Category, number> {
  label: string
}

const categories: Category[] = ['code', 'web', 'communication', 'inactive', 'other']

export function getRange(filter: FilterRange, now = new Date()): RangeBounds {
  const start = new Date(now)
  start.setHours(0, 0, 0, 0)

  if (filter === 'today' || filter === 'custom') {
    return { from: start.getTime(), to: start.getTime() + 86_400_000 - 1 }
  }

  const days = filter === '7d' ? 7 : 30
  start.setDate(start.getDate() - (days - 1))
  return { from: start.getTime(), to: now.getTime() }
}

export function buildDailyBuckets(sessions: Session[]): DailyBucket[] {
  const buckets = new Map<string, DailyBucket>()

  for (const session of sessions) {
    const endedAt = session.ended_at ?? Date.now()
    const day = new Date(session.started_at).toISOString().slice(0, 10)
    const bucket = buckets.get(day) ?? createBucket(day)
    bucket[session.category] += Math.max(0, endedAt - session.started_at)
    buckets.set(day, bucket)
  }

  return [...buckets.values()].sort((a, b) => a.label.localeCompare(b.label))
}

function createBucket(label: string): DailyBucket {
  return categories.reduce<DailyBucket>((bucket, category) => {
    bucket[category] = 0
    return bucket
  }, { label, code: 0, web: 0, communication: 0, inactive: 0, other: 0 })
}
```

- [ ] **Step 5: Run tests**

Run: `pnpm test tests/unit/db.test.ts`

Expected: PASS.

## Task 3: Implement Rust Tauri Backend

**Files:**
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/build.rs`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/src/main.rs`
- Create: `src-tauri/src/classifier.rs`
- Create: `src-tauri/src/db.rs`
- Create: `src-tauri/src/commands.rs`
- Create: `src-tauri/src/tracker.rs`

- [ ] **Step 1: Add Tauri configuration**

Create `src-tauri/Cargo.toml`:

```toml
[package]
name = "timesdev"
version = "0.1.0"
description = "Local-first desktop time tracker for developers"
edition = "2021"

[build-dependencies]
tauri-build = { version = "2", features = [] }

[dependencies]
chrono = { version = "0.4", features = ["serde"] }
rusqlite = { version = "0.32", features = ["bundled"] }
serde = { version = "1", features = ["derive"] }
tauri = { version = "2", features = [] }
tauri-plugin-sql = { version = "2", features = ["sqlite"] }
tokio = { version = "1", features = ["time", "rt-multi-thread"] }
```

Create `src-tauri/build.rs`:

```rust
fn main() {
    tauri_build::build()
}
```

Create `src-tauri/tauri.conf.json`:

```json
{
  "$schema": "https://schema.tauri.app/config/2",
  "productName": "TimesDev",
  "version": "0.1.0",
  "identifier": "dev.timesdev.app",
  "build": {
    "beforeDevCommand": "pnpm dev",
    "beforeBuildCommand": "pnpm build",
    "devUrl": "http://localhost:5173",
    "frontendDist": "../dist"
  },
  "app": {
    "windows": [{ "title": "TimesDev", "width": 960, "height": 760 }]
  }
}
```

- [ ] **Step 2: Implement classifier**

Create `src-tauri/src/classifier.rs`:

```rust
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Category {
    Code,
    Web,
    Communication,
    Inactive,
    Other,
}

pub fn classify_app(app_name: Option<&str>) -> Category {
    let Some(app_name) = app_name else {
        return Category::Inactive;
    };
    let normalized = app_name.trim().to_lowercase();
    if normalized.is_empty() {
        return Category::Inactive;
    }

    for (category, patterns) in rules() {
        if patterns.iter().any(|pattern| normalized.contains(pattern)) {
            return category;
        }
    }

    Category::Other
}

fn rules() -> [(Category, &'static [&'static str]); 3] {
    [
        (Category::Code, &["code", "cursor", "zed", "intellij", "webstorm", "vim", "neovim", "terminal", "iterm", "warp", "ghostty", "xcode"]),
        (Category::Web, &["chrome", "firefox", "safari", "arc", "brave", "edge", "zen"]),
        (Category::Communication, &["slack", "discord", "teams", "zoom", "mail", "outlook", "messages", "telegram", "signal"]),
    ]
}
```

- [ ] **Step 3: Implement database module**

Create `src-tauri/src/db.rs` with `Session`, `DaySummary`, `Database`, migration, and helpers. Use `rusqlite::Connection` behind `Mutex<Connection>` and return `Result<T, String>` at public boundaries.

Required public API:

```rust
pub struct Database { connection: std::sync::Mutex<rusqlite::Connection> }
pub fn init(path: &std::path::Path) -> Result<Database, String>;
pub fn init_memory() -> Result<Database, String>;
impl Database {
    pub fn migrate(&self) -> Result<(), String>;
    pub fn current_session(&self) -> Result<Option<Session>, String>;
    pub fn sessions(&self, from: i64, to: i64) -> Result<Vec<Session>, String>;
    pub fn daily_summary(&self, date: &str) -> Result<DaySummary, String>;
    pub fn open_session(&self, app_name: &str, category: &Category, started_at: i64) -> Result<(), String>;
    pub fn extend_current_session(&self, ended_at: i64) -> Result<(), String>;
    pub fn close_current_session(&self, ended_at: i64) -> Result<(), String>;
}
```

The migration SQL must exactly match the `sessions` schema from `AGENTS.md`.

- [ ] **Step 4: Implement commands**

Create `src-tauri/src/commands.rs`:

```rust
use tauri::State;

use crate::db::{Database, DaySummary, Session};

#[tauri::command]
pub fn get_current_session(db: State<'_, Database>) -> Result<Option<Session>, String> {
    db.current_session()
}

#[tauri::command]
pub fn get_sessions(db: State<'_, Database>, from: i64, to: i64) -> Result<Vec<Session>, String> {
    db.sessions(from, to)
}

#[tauri::command]
pub fn get_daily_summary(db: State<'_, Database>, date: String) -> Result<DaySummary, String> {
    db.daily_summary(&date)
}
```

- [ ] **Step 5: Implement tracker**

Create `src-tauri/src/tracker.rs` with a `start(db: tauri::State<Database>)` or owned app-handle startup function. The loop sleeps 5 seconds, calls `active_window_name()`, classifies it, and uses DB helpers to open, extend, close, or discard sessions. Keep platform-specific logic isolated in `active_window_name()` and return `Ok(None)` on unsupported/unavailable detection.

- [ ] **Step 6: Wire app entry**

Create `src-tauri/src/main.rs`:

```rust
mod classifier;
mod commands;
mod db;
mod tracker;

use commands::{get_current_session, get_daily_summary, get_sessions};

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_sql::Builder::default().build())
        .setup(|app| {
            let data_dir = app.path().app_data_dir().map_err(|error| error.to_string())?;
            std::fs::create_dir_all(&data_dir).map_err(|error| error.to_string())?;
            let database = db::init(&data_dir.join("timesdev.sqlite"))?;
            database.migrate()?;
            app.manage(database);
            tracker::start(app.handle().clone());
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![get_current_session, get_sessions, get_daily_summary])
        .run(tauri::generate_context!())
        .expect("error while running TimesDev");
}
```

- [ ] **Step 7: Verify Rust compile**

Run: `cargo check --manifest-path src-tauri/Cargo.toml`

Expected: PASS.

## Task 4: Add Frontend Store And Command Hooks

**Files:**
- Create: `src/store/useSessionStore.ts`
- Create: `src/hooks/useCurrentSession.ts`
- Create: `src/hooks/useHistory.ts`

- [ ] **Step 1: Create typed Zustand store**

Create `src/store/useSessionStore.ts`:

```ts
import { create } from 'zustand'
import type { FilterRange, Session } from '../types'

interface SessionState {
  filter: FilterRange
  sessions: Session[]
  isLoading: boolean
  error: string | null
  setFilter: (filter: FilterRange) => void
  setSessions: (sessions: Session[]) => void
  setLoading: (isLoading: boolean) => void
  setError: (error: string | null) => void
}

export const useSessionStore = create<SessionState>()((set) => ({
  filter: 'today',
  sessions: [],
  isLoading: false,
  error: null,
  setFilter: (filter) => set({ filter }),
  setSessions: (sessions) => set({ sessions }),
  setLoading: (isLoading) => set({ isLoading }),
  setError: (error) => set({ error }),
}))
```

- [ ] **Step 2: Add hooks**

Create `src/hooks/useCurrentSession.ts`:

```ts
import { invoke } from '@tauri-apps/api/core'
import { useEffect, useState } from 'react'
import type { Session } from '../types'

export function useCurrentSession() {
  const [session, setSession] = useState<Session | null>(null)
  const [error, setError] = useState<string | null>(null)

  useEffect(() => {
    let active = true
    async function load() {
      try {
        const next = await invoke<Session | null>('get_current_session')
        if (active) setSession(next)
      } catch (caught) {
        if (active) setError(caught instanceof Error ? caught.message : String(caught))
      }
    }
    void load()
    const interval = window.setInterval(() => void load(), 5000)
    return () => {
      active = false
      window.clearInterval(interval)
    }
  }, [])

  return { session, error }
}
```

Create `src/hooks/useHistory.ts`:

```ts
import { invoke } from '@tauri-apps/api/core'
import { useEffect } from 'react'
import { getRange } from '../lib/history'
import { useSessionStore } from '../store/useSessionStore'
import type { Session } from '../types'

export function useHistory() {
  const filter = useSessionStore((state) => state.filter)
  const setSessions = useSessionStore((state) => state.setSessions)
  const setLoading = useSessionStore((state) => state.setLoading)
  const setError = useSessionStore((state) => state.setError)

  useEffect(() => {
    let active = true
    const { from, to } = getRange(filter)
    setLoading(true)
    invoke<Session[]>('get_sessions', { from, to })
      .then((sessions) => {
        if (active) setSessions(sessions)
      })
      .catch((caught: unknown) => {
        if (active) setError(caught instanceof Error ? caught.message : String(caught))
      })
      .finally(() => {
        if (active) setLoading(false)
      })
    return () => {
      active = false
    }
  }, [filter, setError, setLoading, setSessions])
}
```

- [ ] **Step 3: Verify TypeScript**

Run: `pnpm build`

Expected: PASS.

## Task 5: Build Dashboard Components

**Files:**
- Create: `src/lib/chartConfig.ts`
- Create: `src/components/FilterChips.tsx`
- Create: `src/components/HistoryChart.tsx`
- Create: `src/components/CurrentSession.tsx`
- Create: `src/components/RecentEntries.tsx`
- Modify: `src/App.tsx`

- [ ] **Step 1: Add chart config**

Create `src/lib/chartConfig.ts`:

```ts
import type { ChartOptions } from 'chart.js'
import { colors } from './colors'
import type { Category } from '../types'

export const categoryColors: Record<Category, string> = colors.category

export const chartOptions: ChartOptions<'bar'> = {
  responsive: true,
  maintainAspectRatio: false,
  plugins: { legend: { labels: { color: colors.secondary } } },
  scales: {
    x: { stacked: true, ticks: { color: colors.secondary }, grid: { color: colors.border } },
    y: { stacked: true, ticks: { color: colors.secondary }, grid: { color: colors.border } },
  },
}
```

- [ ] **Step 2: Add components under 80 lines each**

Create `FilterChips`, `HistoryChart`, `CurrentSession`, and `RecentEntries` in the exact requested order. Each component reads state through hooks/store selectors instead of receiving drilled props.

Required behavior:

- `FilterChips`: renders `Aujourd'hui`, `7j`, `30j`, `Custom`; updates `useSessionStore().setFilter`.
- `HistoryChart`: calls `buildDailyBuckets(useSessionStore().sessions)` and renders stacked bar datasets for all categories.
- `CurrentSession`: calls `useCurrentSession()`, shows `En attente d'activité...` if session is null, and formats elapsed time from `started_at`.
- `RecentEntries`: reads the 10 newest sessions from the store, sorted descending by `started_at`, and shows app name, category badge, and duration.

- [ ] **Step 3: Wire App layout**

Replace `src/App.tsx` with a composition-only component:

```tsx
import CurrentSession from './components/CurrentSession'
import FilterChips from './components/FilterChips'
import HistoryChart from './components/HistoryChart'
import RecentEntries from './components/RecentEntries'
import { useHistory } from './hooks/useHistory'

export default function App() {
  useHistory()

  return (
    <main className="min-h-screen bg-background px-4 py-10 text-primary">
      <div className="mx-auto flex max-w-[860px] flex-col gap-6">
        <header>
          <p className="font-mono text-xs uppercase tracking-[0.2em] text-secondary">Local only</p>
          <h1 className="text-2xl font-semibold tracking-[-0.02em]">TimesDev</h1>
        </header>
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
```

- [ ] **Step 4: Verify build**

Run: `pnpm build`

Expected: PASS and no component exceeds 80 lines.

## Task 6: Add Tests

**Files:**
- Create: `tests/unit/classifier.test.ts`
- Create: `tests/integration/dashboard.spec.ts`

- [ ] **Step 1: Add classifier parity tests**

Create `tests/unit/classifier.test.ts` with a TypeScript copy of the classifier rule behavior for frontend-visible category expectations. Test code/web/communication patterns, inactive blank input, and other fallback.

- [ ] **Step 2: Run unit tests**

Run: `pnpm test`

Expected: PASS.

- [ ] **Step 3: Add Playwright dashboard test**

Create `tests/integration/dashboard.spec.ts`:

```ts
import { expect, test } from '@playwright/test'

test('dashboard renders current session, filters, and recent entries', async ({ page }) => {
  await page.goto('/')
  await expect(page.getByRole('heading', { name: 'TimesDev' })).toBeVisible()
  await expect(page.getByText('Historique')).toBeVisible()
  await page.getByRole('button', { name: '7j' }).click()
  await expect(page.getByRole('button', { name: '7j' })).toHaveAttribute('aria-pressed', 'true')
})
```

- [ ] **Step 4: Run integration tests**

Run: `pnpm test:e2e`

Expected: PASS when the Vite app is available to Playwright. If Playwright is not configured with a web server yet, add `playwright.config.ts` with `webServer.command = 'pnpm dev'` and `use.baseURL = 'http://127.0.0.1:5173'`, then rerun.

## Task 7: Final Verification

**Files:**
- All created files.

- [ ] **Step 1: Run frontend unit tests**

Run: `pnpm test`

Expected: PASS.

- [ ] **Step 2: Run frontend build**

Run: `pnpm build`

Expected: PASS.

- [ ] **Step 3: Run Rust check**

Run: `cargo check --manifest-path src-tauri/Cargo.toml`

Expected: PASS.

- [ ] **Step 4: Run integration tests**

Run: `pnpm test:e2e`

Expected: PASS or a documented environment blocker if Tauri/browser dependencies are unavailable.

- [ ] **Step 5: Report completion**

Summarize implemented files, test results, and any environment limitations. Do not claim tests pass unless the command output confirms it.
