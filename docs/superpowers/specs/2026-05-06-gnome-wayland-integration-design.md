# GNOME Wayland Integration Design

Date: 2026-05-06
Status: Approved for implementation planning

## Goal

Make TimesDev track the active application reliably on Fedora GNOME Wayland. The current Linux tracker only works for X11/XWayland windows through tools such as `xprop`, so native Wayland applications are invisible. The fix is a local GNOME Shell extension installed by the desktop app and queried by the Rust tracker over local D-Bus.

## Scope

Included:

- A local GNOME Shell extension bundled with the Tauri app.
- In-app installation into `~/.local/share/gnome-shell/extensions/timesdev-tracker@local`.
- Tauri commands to check integration status, install the extension, and enable it.
- Rust tracker support for reading the active app through the extension first, with existing Linux fallbacks after it.
- A frontend integration card shown only when GNOME Wayland needs setup.
- Clear user messaging when a GNOME Shell reload or logout/login is required.

Excluded:

- Publishing to extensions.gnome.org.
- Network requests or cloud services.
- Xorg as the main Fedora solution.
- Global input logging, keylogging, or screen capture.
- Manual time correction or settings screens beyond the minimal integration card.

## Architecture

The solution has three pieces:

- `src-tauri/gnome-extension/timesdev-tracker@local/`: bundled GNOME Shell extension source.
- `src-tauri/src/gnome_extension.rs`: Rust installer/status helpers and D-Bus query helpers.
- Existing frontend dashboard: a small integration prompt that calls Tauri commands.

The tracker active-window order becomes:

1. GNOME Shell extension D-Bus provider.
2. Existing Linux X11/XWayland fallback (`xdotool`/`xprop` when available).
3. No active window, recorded as inactive/unknown according to existing tracker behavior.

## GNOME Shell Extension

The extension is installed under this UUID:

```text
timesdev-tracker@local
```

It exposes a session-bus D-Bus object owned by GNOME Shell while the extension is enabled. The object provides one read-only method:

```text
GetActiveWindow() -> (app_id: string, title: string)
```

The extension reads GNOME Shell focus state, prefers the focused app id or WM class for classification, and includes the window title only as secondary display/debug data. It does not persist data and does not send anything over the network.

## Rust Commands

Add these Tauri commands:

```rust
get_gnome_integration_status() -> Result<GnomeIntegrationStatus, String>
install_gnome_extension() -> Result<GnomeIntegrationStatus, String>
enable_gnome_extension() -> Result<GnomeIntegrationStatus, String>
```

`GnomeIntegrationStatus` includes:

- `is_gnome`: current desktop appears to be GNOME.
- `is_wayland`: current session appears to be Wayland.
- `is_installed`: extension files exist at the expected local path.
- `is_enabled`: `gnome-extensions list --enabled` contains the UUID.
- `is_available`: D-Bus provider responds to `GetActiveWindow`.
- `requires_relogin`: installed/enabled but D-Bus provider is not available yet.
- `message`: concise user-facing status text.

## Installation Flow

When the user clicks `Installer l'intégration GNOME`:

1. Rust creates `~/.local/share/gnome-shell/extensions/timesdev-tracker@local`.
2. Rust copies bundled `metadata.json` and `extension.js` into that directory.
3. Rust runs `gnome-extensions enable timesdev-tracker@local` if available.
4. Rust rechecks status.
5. The UI shows either active status or a message asking the user to log out and back in.

The installer is idempotent: rerunning it overwrites the bundled extension files and rechecks status without duplicating anything.

## Frontend Behavior

Add a minimal `GnomeIntegrationCard` component used by `App.tsx` near the top of the dashboard. It calls `get_gnome_integration_status()` on load.

The card is hidden unless all are true:

- Desktop is GNOME.
- Session is Wayland.
- Extension D-Bus provider is not available.

The card provides:

- A short explanation that GNOME Wayland needs a local extension for active-window tracking.
- An install/enable button.
- Loading and error states.
- A relogin message when required.

## Error Handling

Rust commands never panic. Missing `gnome-extensions`, D-Bus failures, permission errors, and unsupported desktop/session values are converted into `GnomeIntegrationStatus` or `String` errors.

The tracker keeps running even if the extension is missing or unavailable. It falls back to existing Linux detection and records no active app when all providers fail.

## Testing

Rust unit tests cover:

- Status interpretation from environment variables.
- Parsing enabled extension output.
- Installer path construction.
- D-Bus active-window output parsing.

Frontend unit coverage is optional for this v1 slice because Node tooling is currently unavailable in the shell, but the component should remain simple and typed.

Verification commands:

```bash
cargo test --manifest-path src-tauri/Cargo.toml
cargo check --manifest-path src-tauri/Cargo.toml
```

When Node/pnpm are available:

```bash
pnpm build
pnpm test
```

## Limitations

GNOME Shell may not load a newly installed extension immediately under Wayland. In that case the app must ask the user to log out and back in. This is expected and should not be treated as an installation failure.

The extension targets GNOME Shell only. Other Wayland compositors require separate providers and remain out of scope for this implementation.
