# AGENTS.md — TimesDev

## Project Overview

TimesDev is a local-first desktop time tracker for developers. It runs silently in the background, detects the active application, classifies it into an activity category, and displays a single-page dashboard with a live session indicator and a filterable history chart.

**No accounts. No cloud. All data stays on the user's machine.**

---

## Stack

| Layer | Technology |
|---|---|
| Desktop shell | Tauri v2 (Rust) |
| Frontend | React 18 + TypeScript |
| Styling | Tailwind CSS v4 |
| Charts | Chart.js + react-chartjs-2 |
| Database | SQLite via `tauri-plugin-sql` |
| State | Zustand |
| Build | Vite |
| Tests | Vitest (unit) + Playwright (integration) |

---

## Project Structure

```
timesdev/
├── src-tauri/
│   ├── src/
│   │   ├── main.rs              # Tauri app entry point
│   │   ├── tracker.rs           # Active window polling loop
│   │   ├── classifier.rs        # App name → activity category
│   │   ├── db.rs                # SQLite queries and migrations
│   │   └── commands.rs          # Tauri commands exposed to frontend
│   ├── Cargo.toml
│   └── tauri.conf.json
├── src/
│   ├── main.tsx
│   ├── App.tsx
│   ├── components/
│   │   ├── CurrentSession.tsx   # Live session card
│   │   ├── HistoryChart.tsx     # Chart.js stacked bar chart
│   │   ├── FilterChips.tsx      # Today / 7d / 30d / Custom
│   │   └── RecentEntries.tsx    # Recent sessions list
│   ├── store/
│   │   └── useSessionStore.ts   # Zustand store
│   ├── hooks/
│   │   ├── useCurrentSession.ts # Polls Tauri for live session
│   │   └── useHistory.ts        # Fetches history from SQLite
│   ├── lib/
│   │   └── chartConfig.ts       # Chart.js color/style config
│   └── types/
│       └── index.ts             # Shared TypeScript types
├── tests/
│   ├── unit/
│   │   ├── classifier.test.ts
│   │   └── db.test.ts
│   └── integration/
│       └── dashboard.spec.ts    # Playwright e2e
├── DESIGN.md
├── AGENTS.md
└── package.json
```

---

## Database Schema

```sql
-- Sessions table: one row per continuous activity block
CREATE TABLE sessions (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  app_name    TEXT    NOT NULL,           -- e.g. "VS Code", "Chrome"
  category    TEXT    NOT NULL,           -- "code" | "web" | "communication" | "inactive" | "other"
  started_at  INTEGER NOT NULL,           -- Unix timestamp (ms)
  ended_at    INTEGER,                    -- NULL if session is ongoing
  duration_ms INTEGER GENERATED ALWAYS AS (
    CASE WHEN ended_at IS NOT NULL THEN ended_at - started_at ELSE NULL END
  ) VIRTUAL
);

CREATE INDEX idx_sessions_started_at ON sessions(started_at);
CREATE INDEX idx_sessions_category   ON sessions(category);
```

---

## Tauri Commands (Rust → Frontend)

```
get_current_session()   → Option<Session>
get_sessions(from: i64, to: i64) → Vec<Session>
get_daily_summary(date: String) → DaySummary
```

All commands are read-only from the frontend's perspective. The Rust tracker writes to the DB directly.

---

## Activity Classification Rules

The classifier in `classifier.rs` maps app names to categories using a priority-ordered rule list:

| Category | App name patterns (case-insensitive, partial match) |
|---|---|
| `code` | `code`, `cursor`, `zed`, `intellij`, `webstorm`, `vim`, `neovim`, `terminal`, `iterm`, `warp`, `ghostty`, `xcode` |
| `web` | `chrome`, `firefox`, `safari`, `arc`, `brave`, `edge`, `zen` |
| `communication` | `slack`, `discord`, `teams`, `zoom`, `mail`, `outlook`, `messages`, `telegram`, `signal` |
| `inactive` | (no active window or idle > 2 minutes) |
| `other` | anything not matched above |

New rules can be added to `classifier.rs` without touching the DB or frontend.

---

## Tracking Behavior

- Poll active window every **5 seconds** using platform-specific APIs:
  - macOS: `NSWorkspace.shared.frontmostApplication`
  - Windows: `GetForegroundWindow` + `GetWindowText`
  - Linux: `xdotool getactivewindow getwindowname`
- If the active app is the same as the current session → extend `ended_at`.
- If the active app changes → close the current session and open a new one.
- If no input for **120 seconds** → close the current session and open an `inactive` one.
- Minimum session duration to persist: **10 seconds** (discard shorter blips).

---

## Frontend Behavior

### Current Session Card
- Polls `get_current_session()` every **5 seconds** via `setInterval`.
- Displays: category badge, app name, elapsed time (computed client-side from `started_at`), start time.
- If no active session: show a subtle "En attente d'activité..." state.

### History Chart
- Calls `get_sessions(from, to)` when the active filter chip changes.
- Chart.js stacked bar chart, one bar per day (or per hour for "Aujourd'hui").
- Colors from `DESIGN.md` semantic palette. Defined once in `chartConfig.ts`.
- Filter state lives in Zustand, not local component state.

### Recent Entries
- Shows the 10 most recent sessions from the current filter period.
- Each row: app name, category badge (pill), duration in monospace.
- Sorted by `started_at` descending.

---

## Design Tokens (from DESIGN.md)

Apply these exactly. Never hardcode colors outside of `chartConfig.ts` and `tailwind.config.ts`.

```ts
// src/lib/colors.ts
export const colors = {
  background:    '#0F0F0F',
  surface:       '#1A1A1A',
  surfaceElevated: '#242424',
  border:        '#2E2E2E',
  primary:       '#F0F0F0',
  secondary:     '#888888',
  category: {
    code:          '#4ADE80',
    web:           '#60A5FA',
    communication: '#A78BFA',
    inactive:      '#555555',
    other:         '#FACC15',
  }
}
```

Border radii: cards `28px`, buttons `20px`, badges and chips `9999px`, chart container `16px`.

---

## TypeScript Types

```ts
// src/types/index.ts

export type Category = 'code' | 'web' | 'communication' | 'inactive' | 'other'

export interface Session {
  id: number
  app_name: string
  category: Category
  started_at: number   // Unix ms
  ended_at: number | null
}

export interface DaySummary {
  date: string         // ISO date "2024-01-15"
  total_ms: number
  by_category: Record<Category, number>
}

export type FilterRange = 'today' | '7d' | '30d' | 'custom'
```

---

## Testing

### Unit tests (Vitest)
- `classifier.test.ts` — test every classification rule with known app names and edge cases.
- `db.test.ts` — test SQL queries against an in-memory SQLite instance.

### Integration tests (Playwright)
- `dashboard.spec.ts` — launch the built Tauri app, seed the DB with fixture data, assert:
  - Current session card renders correct app name and elapsed time.
  - Filter chips update the chart on click.
  - Recent entries show app names (not task names).

Run all tests: `pnpm test`
Run integration only: `pnpm test:e2e`

---

## Coding Rules

- **TypeScript strict mode** — no `any`, no implicit types.
- **No business logic in components** — components render only. Logic lives in hooks or the Zustand store.
- **No hardcoded colors** — always reference `colors.ts` or Tailwind tokens.
- **Rust commands return `Result<T, String>`** — never panic in a Tauri command.
- **All DB writes happen in Rust** — the frontend is read-only against SQLite.
- **One Tauri command per data need** — do not over-fetch and filter client-side.
- Component files: PascalCase. Hook files: camelCase prefixed with `use`. Utility files: camelCase.

---

## Out of Scope for v1

Do not implement, scaffold, or reference:

- User accounts or authentication
- Cloud sync or any network request
- Manual time correction UI
- Export (CSV / JSON)
- Settings screen
- Onboarding flow
- Multi-window or tray icon behavior

---

## Initial Prompt

> Paste this into Opencode or your Superpowers agent to bootstrap the project.

```
You are building TimesDev, a local-first desktop time tracker for developers.
Read AGENTS.md carefully before writing any code — it is the authoritative source for architecture, types, DB schema, classification rules, and coding conventions.
Read DESIGN.md for all visual tokens (colors, radii, typography). Never hardcode a color outside of src/lib/colors.ts.

Start with this sequence:

1. Scaffold the Tauri + React + TypeScript + Tailwind + Vite project structure exactly as defined in AGENTS.md.
2. Create the SQLite schema from AGENTS.md. Add the migration in src-tauri/src/db.rs.
3. Implement the tracker loop in src-tauri/src/tracker.rs — poll active window every 5s, classify via classifier.rs, write sessions to SQLite.
4. Expose the three Tauri commands from AGENTS.md: get_current_session, get_sessions, get_daily_summary.
5. Implement the Zustand store (src/store/useSessionStore.ts) with filter state and session history.
6. Implement useCurrentSession and useHistory hooks.
7. Build the four components in order: FilterChips → HistoryChart → CurrentSession → RecentEntries.
8. Wire everything in App.tsx as a single-page vertical layout (header → CurrentSession → history card with FilterChips + HistoryChart + RecentEntries).
9. Write unit tests for classifier.ts and db.ts.
10. Write the Playwright integration test for the dashboard.

At each step, confirm the step is complete and the relevant tests pass before moving to the next.
Do not implement anything listed under "Out of Scope for v1".
```
