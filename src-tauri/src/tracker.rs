use std::{process::Command, thread, time::Duration};

use tauri::{AppHandle, Manager};

use crate::{classifier::classify_app, db::Database, gnome_extension};

pub fn start(app_handle: AppHandle) {
    thread::spawn(move || loop {
        if let Err(error) = tick(&app_handle) {
            eprintln!("TimesDev tracker error: {error}");
        }
        thread::sleep(Duration::from_secs(5));
    });
}

fn tick(app_handle: &AppHandle) -> Result<(), String> {
    let db = app_handle.state::<Database>();
    let idle_duration = idle_ms()?;
    let is_idle = idle_duration.is_some_and(|duration| duration > 120_000);
    let active_name = if is_idle { None } else { active_window_name()? };
    let category = classify_app(active_name.as_deref());
    let app_name = active_name.unwrap_or_else(|| "Inactive".to_string());
    let now = chrono::Utc::now().timestamp_millis();
    let transition_time = idle_duration
        .filter(|_| is_idle)
        .map(|duration| now - i64::try_from(duration.saturating_sub(120_000)).unwrap_or(0))
        .unwrap_or(now);

    match db.current_session()? {
        Some(current) if current.app_name == app_name && current.category == category.as_str() => {
            db.extend_current_session(now)
        }
        Some(_) => {
            db.close_current_session(transition_time)?;
            db.open_session(&app_name, &category, transition_time)
        }
        None => db.open_session(&app_name, &category, now),
    }
}

fn active_window_name() -> Result<Option<String>, String> {
    #[cfg(target_os = "macos")]
    {
        let output = Command::new("swift")
            .args([
                "-e",
                "import AppKit; print(NSWorkspace.shared.frontmostApplication?.localizedName ?? \"\")",
            ])
            .output();
        let Ok(output) = output else {
            return Ok(None);
        };
        if !output.status.success() {
            return Ok(None);
        }
        let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
        return Ok((!name.is_empty()).then_some(name));
    }

    #[cfg(target_os = "windows")]
    {
        let script = r#"
Add-Type @'
using System;
using System.Text;
using System.Runtime.InteropServices;
public class Win32 {
  [DllImport("user32.dll")] public static extern IntPtr GetForegroundWindow();
  [DllImport("user32.dll")] public static extern int GetWindowText(IntPtr hWnd, StringBuilder text, int count);
}
'@
$builder = New-Object System.Text.StringBuilder 512
$handle = [Win32]::GetForegroundWindow()
[void][Win32]::GetWindowText($handle, $builder, $builder.Capacity)
$builder.ToString()
"#;
        let output = Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .output();
        let Ok(output) = output else {
            return Ok(None);
        };
        if !output.status.success() {
            return Ok(None);
        }
        let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
        return Ok((!name.is_empty()).then_some(name));
    }

    #[cfg(target_os = "linux")]
    {
        if let Some(window) = gnome_extension::active_window_from_extension()? {
            return Ok(Some(window.app_id));
        }

        if let Some(name) = active_window_name_from_xdotool()? {
            return Ok(Some(name));
        }

        return active_window_name_from_xprop();
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        Ok(None)
    }
}

#[cfg(target_os = "linux")]
fn active_window_name_from_xdotool() -> Result<Option<String>, String> {
    let output = Command::new("xdotool")
        .args(["getactivewindow", "getwindowname"])
        .output();
    let Ok(output) = output else {
        return Ok(None);
    };
    if !output.status.success() {
        return Ok(None);
    }
    let name = String::from_utf8_lossy(&output.stdout).trim().to_string();
    Ok((!name.is_empty()).then_some(name))
}

#[cfg(target_os = "linux")]
fn active_window_name_from_xprop() -> Result<Option<String>, String> {
    let root_output = Command::new("xprop")
        .args(["-root", "_NET_ACTIVE_WINDOW"])
        .output();
    let Ok(root_output) = root_output else {
        return Ok(None);
    };
    if !root_output.status.success() {
        return Ok(None);
    }

    let root_text = String::from_utf8_lossy(&root_output.stdout);
    let Some(window_id) = parse_xprop_active_window_id(&root_text) else {
        return Ok(None);
    };

    let window_output = Command::new("xprop")
        .args(["-id", &window_id, "WM_CLASS", "_NET_WM_NAME", "WM_NAME"])
        .output();
    let Ok(window_output) = window_output else {
        return Ok(None);
    };
    if !window_output.status.success() {
        return Ok(None);
    }

    let window_text = String::from_utf8_lossy(&window_output.stdout);
    Ok(parse_xprop_window_name(&window_text))
}

fn parse_xprop_active_window_id(output: &str) -> Option<String> {
    output
        .split('#')
        .nth(1)
        .map(str::trim)
        .filter(|value| *value != "0x0" && !value.is_empty())
        .map(ToOwned::to_owned)
}

fn parse_xprop_window_name(output: &str) -> Option<String> {
    for prefix in ["WM_CLASS", "_NET_WM_NAME", "WM_NAME"] {
        if let Some(line) = output.lines().find(|line| line.starts_with(prefix)) {
            if let Some(value) = parse_last_quoted_value(line) {
                return Some(value);
            }
        }
    }

    None
}

fn parse_last_quoted_value(line: &str) -> Option<String> {
    line.split('"')
        .enumerate()
        .filter_map(|(index, value)| (index % 2 == 1 && !value.trim().is_empty()).then_some(value))
        .last()
        .map(ToOwned::to_owned)
}

fn parse_gdbus_uint64(output: &str) -> Option<u64> {
    let value = output.split("uint64").nth(1).unwrap_or(output);
    let digits: String = value
        .chars()
        .filter(|character| character.is_ascii_digit())
        .collect();

    if digits.is_empty() {
        return None;
    }

    digits.parse().ok()
}

fn command_output_stdout(command: &mut Command) -> Result<Option<String>, String> {
    let output = command.output();
    let Ok(output) = output else {
        return Ok(None);
    };
    if !output.status.success() {
        return Ok(None);
    }

    Ok(Some(
        String::from_utf8_lossy(&output.stdout).trim().to_string(),
    ))
}

fn idle_ms() -> Result<Option<u64>, String> {
    #[cfg(target_os = "macos")]
    {
        let output = Command::new("ioreg").args(["-c", "IOHIDSystem"]).output();
        let Ok(output) = output else {
            return Ok(None);
        };
        if !output.status.success() {
            return Ok(None);
        }
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            if let Some((_, value)) = line.split_once("HIDIdleTime") {
                let digits: String = value
                    .chars()
                    .filter(|character| character.is_ascii_digit())
                    .collect();
                if digits.is_empty() {
                    continue;
                }
                let nanoseconds = digits.parse::<u64>().map_err(|error| error.to_string())?;
                return Ok(Some(nanoseconds / 1_000_000));
            }
        }
        return Ok(None);
    }

    #[cfg(target_os = "windows")]
    {
        let script = r#"
Add-Type @'
using System;
using System.Runtime.InteropServices;
public static class IdleTime {
  [StructLayout(LayoutKind.Sequential)]
  struct LASTINPUTINFO { public uint cbSize; public uint dwTime; }
  [DllImport("user32.dll")] static extern bool GetLastInputInfo(ref LASTINPUTINFO plii);
  public static uint GetIdleMilliseconds() {
    LASTINPUTINFO info = new LASTINPUTINFO();
    info.cbSize = (uint)System.Runtime.InteropServices.Marshal.SizeOf(info);
    GetLastInputInfo(ref info);
    return ((uint)Environment.TickCount - info.dwTime);
  }
}
'@
[IdleTime]::GetIdleMilliseconds()
"#;
        let output = Command::new("powershell")
            .args(["-NoProfile", "-Command", script])
            .output();
        let Ok(output) = output else {
            return Ok(None);
        };
        if !output.status.success() {
            return Ok(None);
        }
        let value = String::from_utf8_lossy(&output.stdout)
            .trim()
            .parse::<u64>();
        return value.map(Some).map_err(|error| error.to_string());
    }

    #[cfg(target_os = "linux")]
    {
        return linux_idle_ms();
    }

    #[cfg(not(any(target_os = "linux", target_os = "macos", target_os = "windows")))]
    {
        Ok(None)
    }
}

#[cfg(target_os = "linux")]
fn linux_idle_ms() -> Result<Option<u64>, String> {
    if let Some(duration) = idle_ms_from_gnome()? {
        return Ok(Some(duration));
    }

    idle_ms_from_xprintidle()
}

#[cfg(target_os = "linux")]
fn idle_ms_from_gnome() -> Result<Option<u64>, String> {
    let output = command_output_stdout(Command::new("gdbus").args([
        "call",
        "--session",
        "--dest",
        "org.gnome.Mutter.IdleMonitor",
        "--object-path",
        "/org/gnome/Mutter/IdleMonitor/Core",
        "--method",
        "org.gnome.Mutter.IdleMonitor.GetIdletime",
    ]))?;

    Ok(output.as_deref().and_then(parse_gdbus_uint64))
}

#[cfg(target_os = "linux")]
fn idle_ms_from_xprintidle() -> Result<Option<u64>, String> {
    let output = command_output_stdout(&mut Command::new("xprintidle"))?;

    output
        .as_deref()
        .map(str::parse::<u64>)
        .transpose()
        .map_err(|error| error.to_string())
}

#[cfg(test)]
mod tests {
    #[test]
    fn parses_xprop_active_window_id() {
        let output = "_NET_ACTIVE_WINDOW(WINDOW): window id # 0x3e00007";

        assert_eq!(
            super::parse_xprop_active_window_id(output),
            Some("0x3e00007".to_string())
        );
    }

    #[test]
    fn parses_xprop_window_class_name() {
        let output = "WM_CLASS(STRING) = \"code\", \"Code\"\n_NET_WM_NAME(UTF8_STRING) = \"main.rs - TimesDev\"";

        assert_eq!(
            super::parse_xprop_window_name(output),
            Some("Code".to_string())
        );
    }

    #[test]
    fn parses_gnome_idle_monitor_output() {
        let output = "(uint64 124578,)";

        assert_eq!(super::parse_gdbus_uint64(output), Some(124_578));
    }
}
