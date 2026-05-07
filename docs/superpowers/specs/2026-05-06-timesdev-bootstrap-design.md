# TimesDev Bootstrap Design

Date: 2026-05-06
Status: Approved for planning

## Goal

Build TimesDev as a local-first desktop time tracker for developers. The app runs in the background, records active application sessions locally in SQLite, classifies sessions by activity category, and displays a single-page React dashboard with the current session, history filters, a stacked activity chart, and recent entries.

The implementation follows `AGENTS.md` as the authoritative architecture and scope source. `docs/design/DESIGN.md` is the authoritative visual design source and will be copied to root `DESIGN.md` during scaffolding so the repository matches the requested structure.

## Scope

Included:

- Tauri v2 desktop shell with Rust backend.
- React 18, TypeScript, Vite frontend.
- Tailwind CSS v4 styling using project design tokens.
- SQLite schema and migrations in Rust.
- Active-window tracking loop polling every 5 seconds.
- App-name classifier with the priority-ordered category rules from `AGENTS.md`.
- Read-only frontend commands: `get_current_session`, `get_sessions`, and `get_daily_summary`.
- Zustand filter and history state.
- Hooks for current-session polling and historical data loading.
- Dashboard components: `FilterChips`, `HistoryChart`, `CurrentSession`, and `RecentEntries`.
- Unit tests for classifier and database behavior.
- Playwright integration test for dashboard behavior.

Excluded:

- Accounts or authentication.
- Cloud sync or network features.
- Manual time correction UI.
- Export features.
- Settings screen.
- Onboarding flow.
- Multi-window or tray behavior.

## Architecture

TimesDev is a single Tauri v2 application. Rust owns all local system integration and persistence. React owns rendering and command consumption.

The Rust backend contains:

- `main.rs`: app entry point, command registration, plugin setup, and tracker startup.
- `classifier.rs`: pure category classification from active app names.
- `db.rs`: SQLite connection setup, migration, and query/write helpers.
- `tracker.rs`: polling loop, active-window detection, idle handling, and session lifecycle management.
- `commands.rs`: read-only Tauri commands exposed to the frontend.

The frontend contains:

- `types/index.ts`: shared TypeScript types matching Rust command responses.
- `lib/colors.ts`: design color constants.
- `lib/chartConfig.ts`: Chart.js colors and display configuration.
- `store/useSessionStore.ts`: typed Zustand store for filters and loaded history.
- `hooks/useCurrentSession.ts`: 5-second polling for the active session.
- `hooks/useHistory.ts`: period calculation and session loading when the selected filter changes.
- `components/*`: presentational dashboard components.
- `App.tsx`: single-page vertical layout.

## Data Model

SQLite stores one row per continuous activity block in `sessions`:

```sql
CREATE TABLE sessions (
  id          INTEGER PRIMARY KEY AUTOINCREMENT,
  app_name    TEXT    NOT NULL,
  category    TEXT    NOT NULL,
  started_at  INTEGER NOT NULL,
  ended_at    INTEGER,
  duration_ms INTEGER GENERATED ALWAYS AS (
    CASE WHEN ended_at IS NOT NULL THEN ended_at - started_at ELSE NULL END
  ) VIRTUAL
);

CREATE INDEX idx_sessions_started_at ON sessions(started_at);
CREATE INDEX idx_sessions_category   ON sessions(category);
```

`ended_at = NULL` represents the currently active session. The frontend treats command responses as read-only.

## Tracking Behavior

The tracker polls every 5 seconds. It detects the active application by platform:

- macOS: `NSWorkspace.shared.frontmostApplication`.
- Windows: `GetForegroundWindow` and `GetWindowText`.
- Linux: `xdotool getactivewindow getwindowname`.

Session lifecycle rules:

- If the active app remains the same, extend the current session.
- If the active app changes, close the current session and open a new one.
- If no input is detected for 120 seconds, close the current session and open an `inactive` session.
- Discard activity blocks shorter than 10 seconds.

For v1 bootstrap, platform-specific active-window code should be minimal and contained so unsupported or unavailable OS commands fail safely instead of panicking.

## Command API

Tauri commands return `Result<T, String>` and are registered with `tauri::generate_handler!`:

- `get_current_session() -> Result<Option<Session>, String>`
- `get_sessions(from: i64, to: i64) -> Result<Vec<Session>, String>`
- `get_daily_summary(date: String) -> Result<DaySummary, String>`

The frontend calls commands through `@tauri-apps/api/core` `invoke` and converts results to typed app data.

## UI Design

The dashboard is a single vertical layout:

1. Header with product name and local-first positioning.
2. `CurrentSession` card showing category, app name, elapsed time, and start time.
3. History card with `FilterChips`, `HistoryChart`, and `RecentEntries`.

Visual rules:

- Use a centered max width of 860px.
- Use dark tonal layers from the design system.
- Use 28px radii for cards, 20px for buttons, 9999px for chips/badges, and 16px for the chart container.
- Use Inter for interface text and JetBrains Mono for durations and timestamps.
- Use activity color only for category badges and chart data.
- Do not hardcode colors in components; use `src/lib/colors.ts`, Tailwind theme tokens, or `chartConfig.ts`.

## State And Data Flow

The Zustand store owns:

- Selected filter range: `today`, `7d`, `30d`, or `custom`.
- Loaded session history for the active range.
- Loading and error state for history requests.

`useCurrentSession` polls `get_current_session()` every 5 seconds and computes elapsed display time client-side from `started_at`.

`useHistory` calculates the `from` and `to` timestamps for the active filter and calls `get_sessions(from, to)` whenever the filter changes. Components receive already-loaded state and remain presentation-focused.

## Error Handling

Rust commands convert database, tracker, and parsing errors to `String` errors. They never panic.

Frontend hooks expose errors to components. The dashboard should show subtle empty or waiting states instead of crashing:

- No current session: `En attente d'activité...`.
- No history data: empty chart and recent-entry state.
- Command failure: concise error copy in the relevant card.

## Testing

Unit tests:

- Classifier tests cover each category pattern, case-insensitive matching, priority order, unknown apps, and inactive input.
- Database tests run against an isolated SQLite database and cover migration, session insertion/update/query, current-session lookup, range queries, and daily summary aggregation.

Integration test:

- Launches the dashboard with seeded fixture data.
- Verifies current session app name and elapsed-time display.
- Verifies filter chip interaction updates the chart.
- Verifies recent entries show app names rather than task names.

Verification sequence:

- Run relevant tests after each implementation step where feasible.
- Run full `pnpm test` before declaring the build complete.
- Run `pnpm test:e2e` for integration verification when the Tauri app and Playwright setup are available.

## Implementation Constraints

- TypeScript strict mode.
- No `any` types.
- No frontend database writes.
- No business logic in components.
- No props-drilling.
- Don't repeat yourself
- Keep it simple, stupid.
- Max 80 lines per component.
- One Tauri command per data need.
- Minimal implementation that satisfies v1 without scaffolding out-of-scope features.
- Follow current setup guidance for Tauri v2 command registration, Vite integration, Tailwind v4 CSS-first configuration, and typed Zustand stores.
