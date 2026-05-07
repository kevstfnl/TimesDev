// Task 1 intentionally defines the GNOME integration API before later commands consume it.
#![allow(dead_code)]

use serde::Serialize;
use std::{env, fs, path::PathBuf, process::Command};

pub const EXTENSION_UUID: &str = "timesdev-tracker@local";
const EXTENSION_METADATA: &str = include_str!("../gnome-extension/timesdev-tracker@local/metadata.json");
const EXTENSION_JS: &str = include_str!("../gnome-extension/timesdev-tracker@local/extension.js");
const DBUS_DEST: &str = "org.gnome.Shell";
const DBUS_PATH: &str = "/dev/timesdev/Tracker";
const DBUS_METHOD: &str = "dev.timesdev.Tracker.GetActiveWindow";

struct BundledExtensionFile {
    name: &'static str,
    contents: &'static str,
}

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
    let is_installed =
        install_dir.join("metadata.json").exists() && install_dir.join("extension.js").exists();
    let is_enabled = enabled_extensions()?
        .map(|output| parse_enabled_extensions(&output))
        .unwrap_or(false);
    let is_available = active_window_from_extension()?.is_some();
    let requires_relogin =
        is_installed_and_enabled_but_unavailable(is_installed, is_enabled, is_available);
    let message = status_message(
        is_gnome,
        is_wayland,
        is_installed,
        is_enabled,
        is_available,
        requires_relogin,
    );

    Ok(GnomeIntegrationStatus {
        is_gnome,
        is_wayland,
        is_installed,
        is_enabled,
        is_available,
        requires_relogin,
        message,
    })
}

pub fn install_extension() -> Result<GnomeIntegrationStatus, String> {
    let install_dir = user_extension_install_dir()?;
    fs::create_dir_all(&install_dir).map_err(|error| error.to_string())?;

    for file in bundled_extension_files() {
        fs::write(install_dir.join(file.name), file.contents).map_err(|error| error.to_string())?;
    }

    enable_extension()
}

pub fn enable_extension() -> Result<GnomeIntegrationStatus, String> {
    required_command_stdout(
        "gnome-extensions",
        &["enable", EXTENSION_UUID],
        "enable GNOME extension",
    )?;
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
    PathBuf::from(home_dir)
        .join(".local/share/gnome-shell/extensions")
        .join(EXTENSION_UUID)
}

pub fn is_gnome_desktop(value: Option<&str>) -> bool {
    value
        .map(|desktop| {
            desktop
                .to_lowercase()
                .split(':')
                .any(|part| part == "gnome")
        })
        .unwrap_or(false)
}

pub fn is_wayland_session(value: Option<&str>) -> bool {
    value
        .map(|session| session.eq_ignore_ascii_case("wayland"))
        .unwrap_or(false)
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

fn bundled_extension_files() -> [BundledExtensionFile; 2] {
    [
        BundledExtensionFile {
            name: "metadata.json",
            contents: EXTENSION_METADATA,
        },
        BundledExtensionFile {
            name: "extension.js",
            contents: EXTENSION_JS,
        },
    ]
}

fn command_stdout(command: &mut Command) -> Result<Option<String>, String> {
    let Ok(output) = command.output() else {
        return Ok(None);
    };

    if !output.status.success() {
        return Ok(None);
    }

    Ok(Some(
        String::from_utf8_lossy(&output.stdout).trim().to_string(),
    ))
}

fn required_command_stdout(
    command_name: &str,
    args: &[&str],
    action_description: &str,
) -> Result<String, String> {
    let output = Command::new(command_name).args(args).output().map_err(|error| {
        format!("Cannot {action_description}: `{command_name}` failed to start: {error}")
    })?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        let detail = if stderr.is_empty() {
            format!("exit status {}", output.status)
        } else {
            stderr
        };

        return Err(format!(
            "Cannot {action_description}: `{command_name}` failed: {detail}"
        ));
    }

    Ok(String::from_utf8_lossy(&output.stdout).trim().to_string())
}

fn is_installed_and_enabled_but_unavailable(
    is_installed: bool,
    is_enabled: bool,
    is_available: bool,
) -> bool {
    is_installed && is_enabled && !is_available
}

fn status_message(
    is_gnome: bool,
    is_wayland: bool,
    is_installed: bool,
    is_enabled: bool,
    is_available: bool,
    requires_relogin: bool,
) -> String {
    if !is_gnome || !is_wayland {
        return "L'integration GNOME Wayland n'est pas requise sur cette session.".to_string();
    }

    if is_available {
        return "L'integration GNOME Wayland est active.".to_string();
    }

    if requires_relogin {
        return "Extension installee. Deconnecte-toi puis reconnecte-toi pour activer le tracking GNOME Wayland."
            .to_string();
    }

    if is_installed && !is_enabled {
        return "Extension installee mais pas encore activee.".to_string();
    }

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
        assert_eq!(
            extension_install_dir("/home/kev"),
            PathBuf::from("/home/kev/.local/share/gnome-shell/extensions/timesdev-tracker@local"),
        );
    }

    #[test]
    fn parses_enabled_extension_list() {
        assert!(parse_enabled_extensions(
            "dash-to-dock@micxgx.gmail.com\ntimesdev-tracker@local\n"
        ));
        assert!(!parse_enabled_extensions("dash-to-dock@micxgx.gmail.com\n"));
    }

    #[test]
    fn parses_gdbus_active_window_tuple() {
        assert_eq!(
            parse_active_window_output("('org.gnome.Nautilus.desktop', 'Home')"),
            Some(ActiveWindow {
                app_id: "org.gnome.Nautilus.desktop".to_string(),
                title: "Home".to_string()
            }),
        );
    }

    #[test]
    fn ignores_empty_gdbus_active_window_tuple() {
        assert_eq!(parse_active_window_output("('', '')"), None);
    }

    #[test]
    fn unavailable_command_output_returns_none() {
        let output = command_stdout(&mut Command::new("timesdev-definitely-missing-command"))
            .expect("missing commands should not be errors");

        assert_eq!(output, None);
    }

    #[test]
    fn bundled_extension_files_are_embedded() {
        assert!(bundled_extension_files()
            .iter()
            .any(|file| file.name == "metadata.json" && file.contents.contains(EXTENSION_UUID)));
        assert!(bundled_extension_files().iter().any(|file| {
            file.name == "extension.js" && file.contents.contains("dev.timesdev.Tracker")
        }));
    }

    #[test]
    fn bundled_metadata_supports_gnome_50() {
        assert!(EXTENSION_METADATA.contains("\"50\""));
    }

    #[test]
    fn required_command_output_reports_missing_command() {
        let error = required_command_stdout(
            "timesdev-definitely-missing-command",
            &[],
            "enable GNOME extension",
        )
        .expect_err("missing explicit enable command should be actionable");

        assert!(error.contains("enable GNOME extension"));
        assert!(error.contains("timesdev-definitely-missing-command"));
    }

    #[test]
    fn explains_relogin_when_extension_is_enabled_but_unavailable() {
        assert_eq!(
            status_message(true, true, true, true, false, true),
            "Extension installee. Deconnecte-toi puis reconnecte-toi pour activer le tracking GNOME Wayland."
        );
    }
}
