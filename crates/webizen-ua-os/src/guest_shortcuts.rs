// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND-4.0

//! Per-app Desktop & Start Menu / Applications shortcut installer for the
//! Windows and macOS Guest Shell.
//!
//! Generates distinct per-app `.ico` icons and OS shortcuts that launch
//! `webizen-os-shell --app <slug>`, forwarding instantly to the running
//! background Webizen tray host.

use crate::client_os_icon::generate_tinted_app_ico_bytes;
use crate::ui_lexicon::{GuestAppKind, UiLexicon};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledAppShortcut {
    pub slug: String,
    pub display_name: String,
    pub icon_path: PathBuf,
    pub shortcut_paths: Vec<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShortcutInstallReceipt {
    pub executable: PathBuf,
    pub icons_dir: PathBuf,
    pub installed: Vec<InstalledAppShortcut>,
    pub notes: Vec<String>,
}

pub fn ensure_per_app_icons(storage_dir: &Path) -> Result<Vec<(GuestAppKind, PathBuf)>, String> {
    let icons_dir = storage_dir.join("icons");
    fs::create_dir_all(&icons_dir)
        .map_err(|e| format!("create icons dir {}: {e}", icons_dir.display()))?;
    let mut out = Vec::new();
    for &app in GuestAppKind::PRIMARY_SHORTCUTS {
        let icon_path = icons_dir.join(format!("webizen-{}.ico", app.slug()));
        let bytes = generate_tinted_app_ico_bytes(app.icon_accent_rgb())?;
        fs::write(&icon_path, &bytes)
            .map_err(|e| format!("write {}: {e}", icon_path.display()))?;
        out.push((app, icon_path));
    }
    Ok(out)
}

/// Installs distinct Desktop and Start Menu shortcuts for primary Webizen apps
/// (`Webizen Browser`, `Hypermedia Library`, `Poet`, `Sanctuary`, `Webizen Setup`).
pub fn install_guest_app_shortcuts(
    storage_dir: &Path,
    executable: &Path,
    locale: &str,
    include_desktop: bool,
) -> Result<ShortcutInstallReceipt, String> {
    let lex = UiLexicon::embedded();
    let icons = ensure_per_app_icons(storage_dir)?;
    let icons_dir = storage_dir.join("icons");
    let mut installed = Vec::new();
    let mut notes = Vec::new();

    #[cfg(windows)]
    {
        let start_menu_dir = std::env::var_os("APPDATA")
            .map(PathBuf::from)
            .map(|p| p.join("Microsoft").join("Windows").join("Start Menu").join("Programs").join("Webizen"));
        let desktop_dir = if include_desktop {
            std::env::var_os("USERPROFILE")
                .map(PathBuf::from)
                .map(|p| p.join("Desktop"))
        } else {
            None
        };

        if let Some(ref dir) = start_menu_dir {
            let _ = fs::create_dir_all(dir);
        }

        for (app, icon_path) in icons {
            let name = lex.label(app.concept_iri(), locale).to_string();
            let args = format!("--app {}", app.slug());
            let mut shortcut_paths = Vec::new();

            if let Some(ref dir) = start_menu_dir {
                let lnk = dir.join(format!("{name}.lnk"));
                if create_windows_lnk(&lnk, executable, &args, &icon_path, &name).is_ok() {
                    shortcut_paths.push(lnk);
                }
            }
            if let Some(ref dir) = desktop_dir {
                let lnk = dir.join(format!("{name}.lnk"));
                if create_windows_lnk(&lnk, executable, &args, &icon_path, &name).is_ok() {
                    shortcut_paths.push(lnk);
                }
            }
            installed.push(InstalledAppShortcut {
                slug: app.slug().to_string(),
                display_name: name,
                icon_path,
                shortcut_paths,
            });
        }
        notes.push("Windows Start Menu & Desktop shortcuts point to the single background Webizen host via --app <slug>.".into());
    }

    #[cfg(not(windows))]
    {
        let _ = include_desktop;
        for (app, icon_path) in icons {
            let name = lex.label(app.concept_iri(), locale).to_string();
            installed.push(InstalledAppShortcut {
                slug: app.slug().to_string(),
                display_name: name,
                icon_path,
                shortcut_paths: Vec::new(),
            });
        }
        notes.push("Generated per-app icons; OS shortcut registration runs on Windows/macOS installer hosts.".into());
    }

    Ok(ShortcutInstallReceipt {
        executable: executable.to_path_buf(),
        icons_dir,
        installed,
        notes,
    })
}

#[cfg(windows)]
fn create_windows_lnk(
    lnk_path: &Path,
    target: &Path,
    arguments: &str,
    icon_path: &Path,
    description: &str,
) -> Result<(), String> {
    use std::process::Command;

    let esc = |s: &str| s.replace('\'', "''");
    let script = format!(
        "$ws = New-Object -ComObject WScript.Shell; \
         $s = $ws.CreateShortcut('{lnk}'); \
         $s.TargetPath = '{target}'; \
         $s.Arguments = '{args}'; \
         $s.IconLocation = '{icon},0'; \
         $s.Description = '{desc}'; \
         $s.Save()",
        lnk = esc(&lnk_path.display().to_string()),
        target = esc(&target.display().to_string()),
        args = esc(arguments),
        icon = esc(&icon_path.display().to_string()),
        desc = esc(description),
    );
    let status = Command::new("powershell")
        .args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command", &script])
        .status()
        .map_err(|e| format!("powershell shortcut creation failed: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err(format!("shortcut creation exited with {status}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generates_distinct_per_app_ico_files() {
        let dir = std::env::temp_dir().join(format!("webizen-icons-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let icons = ensure_per_app_icons(&dir).expect("generate per-app icons");
        assert_eq!(icons.len(), GuestAppKind::PRIMARY_SHORTCUTS.len());
        let browser_bytes = fs::read(&icons[0].1).unwrap();
        let library_bytes = fs::read(&icons[1].1).unwrap();
        assert_eq!(&browser_bytes[0..4], &[0, 0, 1, 0]);
        assert_ne!(browser_bytes, library_bytes);
        let _ = fs::remove_dir_all(&dir);
    }
}
