# GNOME Wayland Integration Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Add an in-app installable GNOME Shell extension so TimesDev can track native Fedora GNOME Wayland active applications.

**Architecture:** Bundle a local GNOME Shell extension in `src-tauri/gnome-extension/timesdev-tracker@local`, install it into the user's local GNOME extensions directory from Rust, and expose status/install/enable commands to React. The Rust tracker queries the extension over session D-Bus before falling back to the existing Linux X11/XWayland providers.

**Tech Stack:** Tauri v2, Rust standard library process/filesystem APIs, GNOME Shell JavaScript extension, session D-Bus via `gdbus`, React 18 + TypeScript.

---

## File Structure

- Create `src-tauri/gnome-extension/timesdev-tracker@local/metadata.json`: GNOME extension metadata with UUID and supported shell versions.
- Create `src-tauri/gnome-extension/timesdev-tracker@local/extension.js`: GNOME Shell extension that exports a D-Bus object with `GetActiveWindow() -> (ss)`.
- Create `src-tauri/src/gnome_extension.rs`: Rust status/install/enable helpers and D-Bus active-window provider.
- Modify `src-tauri/src/tracker.rs`: call the GNOME extension provider before X11/XWayland fallbacks.
- Modify `src-tauri/src/commands.rs`: expose GNOME integration Tauri commands.
- Modify `src-tauri/src/main.rs`: register new module and commands.
- Create `src/types/gnomeIntegration.ts`: frontend command response type.
- Create `src/hooks/useGnomeIntegration.ts`: load status and run installation/enable commands.
- Create `src/components/GnomeIntegrationCard.tsx`: minimal setup card shown on GNOME Wayland when extension is unavailable.
- Modify `src/App.tsx`: render the setup card near the top of the dashboard.

## Task 1: Add GNOME Integration Rust Module Tests

**Files:**
- Create: `src-tauri/src/gnome_extension.rs`
- Modify: `src-tauri/src/main.rs`

- [ ] **Step 1: Create the module with failing unit tests**

Create `src-tauri/src/gnome_extension.rs` with only constants, type declarations, helper signatures, and tests:

```rust
use serde::Serialize;
use std::path::PathBuf;

pub const EXTENSION_UUID: &str = "timesdev-tracker@local";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct GnomeIntegrationStatus {
    pub is_gnome: bool,
    pub is_wayland: bool,
    pub is_installed: bool,
    pub is_enabled: bool,
    pub is_available: bool,
    pub requires_relogin: bool,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveWindow {
    pub app_id: String,
    pub title: String,
}

pub fn extension_install_dir(home_dir: &str) -> PathBuf {
    PathBuf::from(home_dir)
        .join(".local/share/gnome-shell/extensions")
        .join(EXTENSION_UUID)
}

pub fn is_gnome_desktop(value: Option<&str>) -> bool {
    value
        .map(|desktop| desktop.to_lowercase().split(':').any(|part| part == "gnome"))
        .unwrap_or(false)
}

pub fn is_wayland_session(value: Option<&str>) -> bool {
    value.map(|session| session.eq_ignore_ascii_case("wayland")).unwrap_or(false)
}

pub fn parse_enabled_extensions(output: &str) -> bool {
    output.lines().any(|line| line.trim() == EXTENSION_UUID)
}

pub fn parse_active_window_output(output: &str) -> Option<ActiveWindow> {
    let values: Vec<String> = output
        .split('\'')
        .enumerate()
        .filter_map(|(index, value)| (index % 2 == 1).then_some(value.to_string()))
        .collect();

    let app_id = values.first()?.trim().to_string();
    let title = values.get(1).cloned().unwrap_or_default();

    (!app_id.is_empty()).then_some(ActiveWindow { app_id, title })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_gnome_wayland_environment_values() {
        assert!(is_gnome_desktop(Some("GNOME")));
        assert!(is_gnome_desktop(Some("ubuntu:GNOME")));
        assert!(!is_gnome_desktop(Some("KDE")));
        assert!(is_wayland_session(Some("wayland")));
        assert!(!is_wayland_session(Some("x11")));
    }

    #[test]
    fn builds_local_extension_install_path() {
        assert_eq!(
            extension_install_dir("/home/kev"),
            PathBuf::from("/home/kev/.local/share/gnome-shell/extensions/timesdev-tracker@local"),
        );
    }

    #[test]
    fn parses_enabled_extension_list() {
        assert!(parse_enabled_extensions("dash-to-dock@micxgx.gmail.com\ntimesdev-tracker@local\n"));
        assert!(!parse_enabled_extensions("dash-to-dock@micxgx.gmail.com\n"));
    }

    #[test]
    fn parses_gdbus_active_window_tuple() {
        assert_eq!(
            parse_active_window_output("('org.gnome.Nautilus.desktop', 'Home')"),
            Some(ActiveWindow { app_id: "org.gnome.Nautilus.desktop".to_string(), title: "Home".to_string() }),
        );
    }
}
```

Modify `src-tauri/src/main.rs` to include the module:

```rust
mod classifier;
mod commands;
mod db;
mod gnome_extension;
mod tracker;
```

- [ ] **Step 2: Run tests to verify RED**

Run:

```bash
cargo test --manifest-path src-tauri/Cargo.toml gnome_extension::tests
```

Expected: PASS because this task is only parser/path tests and includes the minimal parser implementation. If it fails, fix only the helper/test mismatch before continuing.

## Task 2: Add Bundled GNOME Shell Extension

**Files:**
- Create: `src-tauri/gnome-extension/timesdev-tracker@local/metadata.json`
- Create: `src-tauri/gnome-extension/timesdev-tracker@local/extension.js`

- [ ] **Step 1: Add extension metadata**

Create `src-tauri/gnome-extension/timesdev-tracker@local/metadata.json`:

```json
{
  "uuid": "timesdev-tracker@local",
  "name": "TimesDev Tracker",
  "description": "Expose the focused GNOME Wayland application to the local TimesDev desktop app.",
  "shell-version": ["45", "46", "47", "48", "49"],
  "version": 1
}
```

- [ ] **Step 2: Add extension D-Bus provider**

Create `src-tauri/gnome-extension/timesdev-tracker@local/extension.js`:

```js
import Gio from 'gi://Gio'
import { Extension } from 'resource:///org/gnome/shell/extensions/extension.js'

const DBUS_XML = `
<node>
  <interface name="dev.timesdev.Tracker">
    <method name="GetActiveWindow">
      <arg type="s" name="appId" direction="out" />
      <arg type="s" name="title" direction="out" />
    </method>
  </interface>
</node>`

const OBJECT_PATH = '/dev/timesdev/Tracker'

export default class TimesDevTrackerExtension extends Extension {
  enable() {
    this._dbus = Gio.DBusExportedObject.wrapJSObject(DBUS_XML, this)
    this._dbus.export(Gio.DBus.session, OBJECT_PATH)
  }

  disable() {
    if (this._dbus) {
      this._dbus.unexport()
      this._dbus = null
    }
  }

  GetActiveWindow() {
    const focusWindow = global.display.focus_window

    if (!focusWindow) {
      return ['', '']
    }

    const app = focusWindow.get_compositor_private?.()?.get_meta_window?.()?.get_gtk_application_id?.()
    const wmClass = focusWindow.get_wm_class?.() ?? ''
    const title = focusWindow.get_title?.() ?? ''

    return [app || wmClass || title, title]
  }
}
```

- [ ] **Step 3: Verify files are present**

Run:

```bash
cargo check --manifest-path src-tauri/Cargo.toml
```

Expected: PASS. The extension files are not compiled by Rust, but this confirms the project still compiles.

## Task 3: Implement Rust Install, Enable, Status, And D-Bus Provider

**Files:**
- Modify: `src-tauri/src/gnome_extension.rs`

- [ ] **Step 1: Replace `gnome_extension.rs` with full implementation**

Replace `src-tauri/src/gnome_extension.rs` with:

```rust
use serde::Serialize;
use std::{env, fs, path::PathBuf, process::Command};

pub const EXTENSION_UUID: &str = "timesdev-tracker@local";
const EXTENSION_SOURCE: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/gnome-extension/timesdev-tracker@local");
const DBUS_DEST: &str = "org.gnome.Shell";
const DBUS_PATH: &str = "/dev/timesdev/Tracker";
const DBUS_METHOD: &str = "dev.timesdev.Tracker.GetActiveWindow";

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct GnomeIntegrationStatus {
    pub is_gnome: bool,
    pub is_wayland: bool,
    pub is_installed: bool,
    pub is_enabled: bool,
    pub is_available: bool,
    pub requires_relogin: bool,
    pub message: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ActiveWindow {
    pub app_id: String,
    pub title: String,
}

pub fn get_status() -> Result<GnomeIntegrationStatus, String> {
    let is_gnome = is_gnome_desktop(env::var("XDG_CURRENT_DESKTOP").ok().as_deref());
    let is_wayland = is_wayland_session(env::var("XDG_SESSION_TYPE").ok().as_deref());
    let install_dir = user_extension_install_dir()?;
    let is_installed = install_dir.join("metadata.json").exists() && install_dir.join("extension.js").exists();
    let is_enabled = enabled_extensions()?.map(|output| parse_enabled_extensions(&output)).unwrap_or(false);
    let is_available = active_window_from_extension()?.is_some();
    let requires_relogin = is_installed && is_enabled && !is_available;
    let message = status_message(is_gnome, is_wayland, is_installed, is_enabled, is_available, requires_relogin);

    Ok(GnomeIntegrationStatus { is_gnome, is_wayland, is_installed, is_enabled, is_available, requires_relogin, message })
}

pub fn install_extension() -> Result<GnomeIntegrationStatus, String> {
    let install_dir = user_extension_install_dir()?;
    fs::create_dir_all(&install_dir).map_err(|error| error.to_string())?;

    for file_name in ["metadata.json", "extension.js"] {
        fs::copy(PathBuf::from(EXTENSION_SOURCE).join(file_name), install_dir.join(file_name)).map_err(|error| error.to_string())?;
    }

    let _ = enable_extension();
    get_status()
}

pub fn enable_extension() -> Result<GnomeIntegrationStatus, String> {
    let _ = command_stdout(Command::new("gnome-extensions").args(["enable", EXTENSION_UUID]))?;
    get_status()
}

pub fn active_window_from_extension() -> Result<Option<ActiveWindow>, String> {
    let output = command_stdout(Command::new("gdbus").args([
        "call",
        "--session",
        "--dest",
        DBUS_DEST,
        "--object-path",
        DBUS_PATH,
        "--method",
        DBUS_METHOD,
    ]))?;

    Ok(output.as_deref().and_then(parse_active_window_output))
}

pub fn extension_install_dir(home_dir: &str) -> PathBuf {
    PathBuf::from(home_dir).join(".local/share/gnome-shell/extensions").join(EXTENSION_UUID)
}

pub fn is_gnome_desktop(value: Option<&str>) -> bool {
    value.map(|desktop| desktop.to_lowercase().split(':').any(|part| part == "gnome")).unwrap_or(false)
}

pub fn is_wayland_session(value: Option<&str>) -> bool {
    value.map(|session| session.eq_ignore_ascii_case("wayland")).unwrap_or(false)
}

pub fn parse_enabled_extensions(output: &str) -> bool {
    output.lines().any(|line| line.trim() == EXTENSION_UUID)
}

pub fn parse_active_window_output(output: &str) -> Option<ActiveWindow> {
    let values: Vec<String> = output
        .split('\'')
        .enumerate()
        .filter_map(|(index, value)| (index % 2 == 1).then_some(value.to_string()))
        .collect();

    let app_id = values.first()?.trim().to_string();
    let title = values.get(1).cloned().unwrap_or_default();

    (!app_id.is_empty()).then_some(ActiveWindow { app_id, title })
}

fn user_extension_install_dir() -> Result<PathBuf, String> {
    let home = env::var("HOME").map_err(|_| "HOME is not set".to_string())?;
    Ok(extension_install_dir(&home))
}

fn enabled_extensions() -> Result<Option<String>, String> {
    command_stdout(Command::new("gnome-extensions").args(["list", "--enabled"]))
}

fn command_stdout(command: &mut Command) -> Result<Option<String>, String> {
    let output = command.output();
    let Ok(output) = output else { return Ok(None); };
    if !output.status.success() { return Ok(None); }
    Ok(Some(String::from_utf8_lossy(&output.stdout).trim().to_string()))
}

fn status_message(is_gnome: bool, is_wayland: bool, is_installed: bool, is_enabled: bool, is_available: bool, requires_relogin: bool) -> String {
    if !is_gnome || !is_wayland { return "L'integration GNOME Wayland n'est pas requise sur cette session.".to_string(); }
    if is_available { return "L'integration GNOME Wayland est active.".to_string(); }
    if requires_relogin { return "Extension installee. Deconnecte-toi puis reconnecte-toi pour activer le tracking GNOME Wayland.".to_string(); }
    if is_installed && !is_enabled { return "Extension installee mais pas encore activee.".to_string(); }
    "Installe l'integration GNOME pour suivre les applications Wayland natives.".to_string()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn detects_gnome_wayland_environment_values() {
        assert!(is_gnome_desktop(Some("GNOME")));
        assert!(is_gnome_desktop(Some("ubuntu:GNOME")));
        assert!(!is_gnome_desktop(Some("KDE")));
        assert!(is_wayland_session(Some("wayland")));
        assert!(!is_wayland_session(Some("x11")));
    }

    #[test]
    fn builds_local_extension_install_path() {
        assert_eq!(extension_install_dir("/home/kev"), PathBuf::from("/home/kev/.local/share/gnome-shell/extensions/timesdev-tracker@local"));
    }

    #[test]
    fn parses_enabled_extension_list() {
        assert!(parse_enabled_extensions("dash-to-dock@micxgx.gmail.com\ntimesdev-tracker@local\n"));
        assert!(!parse_enabled_extensions("dash-to-dock@micxgx.gmail.com\n"));
    }

    #[test]
    fn parses_gdbus_active_window_tuple() {
        assert_eq!(
            parse_active_window_output("('org.gnome.Nautilus.desktop', 'Home')"),
            Some(ActiveWindow { app_id: "org.gnome.Nautilus.desktop".to_string(), title: "Home".to_string() }),
        );
    }
}
```

- [ ] **Step 2: Run Rust tests**

Run:

```bash
cargo test --manifest-path src-tauri/Cargo.toml gnome_extension::tests
```

Expected: 4 tests pass.

## Task 4: Wire GNOME Provider Into Tracker

**Files:**
- Modify: `src-tauri/src/tracker.rs`

- [ ] **Step 1: Add GNOME provider before Linux fallbacks**

In `src-tauri/src/tracker.rs`, modify the imports and Linux branch.

Change:

```rust
use crate::{classifier::classify_app, db::Database};
```

To:

```rust
use crate::{classifier::classify_app, db::Database, gnome_extension};
```

In `active_window_name()` Linux block, put this before `active_window_name_from_xdotool()`:

```rust
        if let Some(window) = gnome_extension::active_window_from_extension()? {
            return Ok(Some(window.app_id));
        }
```

- [ ] **Step 2: Run Rust check**

Run:

```bash
cargo check --manifest-path src-tauri/Cargo.toml
```

Expected: PASS.

## Task 5: Expose Tauri Commands

**Files:**
- Modify: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/main.rs`

- [ ] **Step 1: Add command wrappers**

Append to `src-tauri/src/commands.rs`:

```rust
use crate::gnome_extension::{self, GnomeIntegrationStatus};

#[tauri::command]
pub fn get_gnome_integration_status() -> Result<GnomeIntegrationStatus, String> {
    gnome_extension::get_status()
}

#[tauri::command]
pub fn install_gnome_extension() -> Result<GnomeIntegrationStatus, String> {
    gnome_extension::install_extension()
}

#[tauri::command]
pub fn enable_gnome_extension() -> Result<GnomeIntegrationStatus, String> {
    gnome_extension::enable_extension()
}
```

If `commands.rs` already has imports at the top, merge the `use crate::gnome_extension...` line with the existing import section rather than duplicating unrelated imports.

- [ ] **Step 2: Register commands in main**

In `src-tauri/src/main.rs`, update the commands import:

```rust
use commands::{
    enable_gnome_extension, get_current_session, get_daily_summary, get_gnome_integration_status,
    get_sessions, install_gnome_extension,
};
```

Update `tauri::generate_handler!`:

```rust
.invoke_handler(tauri::generate_handler![
    get_current_session,
    get_sessions,
    get_daily_summary,
    get_gnome_integration_status,
    install_gnome_extension,
    enable_gnome_extension
])
```

- [ ] **Step 3: Run Rust tests and check**

Run:

```bash
cargo test --manifest-path src-tauri/Cargo.toml
cargo check --manifest-path src-tauri/Cargo.toml
```

Expected: all Rust tests pass and check passes.

## Task 6: Add Frontend Integration Card

**Files:**
- Create: `src/types/gnomeIntegration.ts`
- Create: `src/hooks/useGnomeIntegration.ts`
- Create: `src/components/GnomeIntegrationCard.tsx`
- Modify: `src/App.tsx`

- [ ] **Step 1: Add frontend type**

Create `src/types/gnomeIntegration.ts`:

```ts
export interface GnomeIntegrationStatus {
  is_gnome: boolean
  is_wayland: boolean
  is_installed: boolean
  is_enabled: boolean
  is_available: boolean
  requires_relogin: boolean
  message: string
}
```

- [ ] **Step 2: Add hook**

Create `src/hooks/useGnomeIntegration.ts`:

```ts
import { invoke } from '@tauri-apps/api/core'
import { useEffect, useState } from 'react'

import type { GnomeIntegrationStatus } from '../types/gnomeIntegration'

export function useGnomeIntegration() {
  const [status, setStatus] = useState<GnomeIntegrationStatus | null>(null)
  const [isLoading, setIsLoading] = useState(true)
  const [error, setError] = useState<string | null>(null)

  async function refresh() {
    setIsLoading(true)
    try {
      setStatus(await invoke<GnomeIntegrationStatus>('get_gnome_integration_status'))
      setError(null)
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : String(caught))
    } finally {
      setIsLoading(false)
    }
  }

  async function install() {
    setIsLoading(true)
    try {
      setStatus(await invoke<GnomeIntegrationStatus>('install_gnome_extension'))
      setError(null)
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : String(caught))
    } finally {
      setIsLoading(false)
    }
  }

  useEffect(() => {
    void refresh()
  }, [])

  return { status, isLoading, error, install, refresh }
}
```

- [ ] **Step 3: Add card component**

Create `src/components/GnomeIntegrationCard.tsx`:

```tsx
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
```

- [ ] **Step 4: Render card in App**

Modify `src/App.tsx` to import and render the card before `CurrentSession`:

```tsx
import GnomeIntegrationCard from './components/GnomeIntegrationCard'
```

Then render:

```tsx
<GnomeIntegrationCard />
<CurrentSession />
```

- [ ] **Step 5: Verify frontend when Node is available**

Run:

```bash
pnpm build
```

Expected: TypeScript and Vite build pass. If `pnpm` is unavailable, record the blocker exactly.

## Task 7: Runtime Fedora GNOME Verification

**Files:**
- Runtime state outside repo: `~/.local/share/gnome-shell/extensions/timesdev-tracker@local`

- [ ] **Step 1: Start desktop app**

Run:

```bash
pnpm tauri dev
```

Expected: TimesDev opens. If `pnpm` is unavailable, run from the user's normal shell where Node/pnpm are configured.

- [ ] **Step 2: Install integration from UI**

Click `Installer l'integration GNOME`.

Expected: extension files are written to:

```text
~/.local/share/gnome-shell/extensions/timesdev-tracker@local/metadata.json
~/.local/share/gnome-shell/extensions/timesdev-tracker@local/extension.js
```

- [ ] **Step 3: Check GNOME extension status**

Run:

```bash
gnome-extensions list --enabled | grep timesdev-tracker@local
```

Expected: `timesdev-tracker@local` appears. If it does not, run:

```bash
gnome-extensions enable timesdev-tracker@local
```

- [ ] **Step 4: Re-login if D-Bus provider is unavailable**

If the UI says a relogin is required, log out and log back into GNOME, then reopen TimesDev.

Expected: the integration card disappears after the extension D-Bus provider responds.

- [ ] **Step 5: Verify native Wayland app tracking**

Focus at least two native GNOME apps, for example Files and Terminal, waiting at least 5 seconds per app.

Expected: TimesDev current session changes app name/category after each focus change.

## Task 8: Final Verification

**Files:**
- All files touched by Tasks 1-6.

- [ ] **Step 1: Run Rust tests**

Run:

```bash
cargo test --manifest-path src-tauri/Cargo.toml
```

Expected: all Rust tests pass.

- [ ] **Step 2: Run Rust check**

Run:

```bash
cargo check --manifest-path src-tauri/Cargo.toml
```

Expected: check passes.

- [ ] **Step 3: Run frontend build when available**

Run:

```bash
pnpm build
```

Expected: build passes. If the shell still lacks `node`/`pnpm`, report the exact command-not-found output.

- [ ] **Step 4: Report completion with evidence**

Report the exact verification commands run and their outputs. Do not claim GNOME runtime tracking works unless the user has completed the runtime verification steps or the app was tested in an active GNOME session.
