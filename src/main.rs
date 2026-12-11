// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND-4.0

#![cfg_attr(not(test), windows_subsystem = "windows")]

mod app;
mod components;
mod guest_ipc;
mod state;
mod tray;
pub mod uat;

use aether::prelude::*;
use app::App;
use guest_ipc::{GuestIpcCommand, GuestStartupOptions};
use state::init_session;
use std::path::PathBuf;
use webizen_ua_os::{
    default_client_os_dist_dir, generate_dual_sku_delivery_artifacts,
    generate_tri_target_debian_suite, install_guest_app_shortcuts,
    package_client_os_guest_installers, run_updater, upgrade_browser_product_independent,
    ClientOsPackagingConfig, DeviceSession, GuestAppKind, UpdateAction,
};

fn register_fonts_in_dir(
    ctx: &mut aether_native::FontContext,
    dir: &std::path::Path,
    count: &mut usize,
) {
    use std::sync::Arc;
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            register_fonts_in_dir(ctx, &path, count);
            continue;
        }
        let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
            continue;
        };
        if !matches!(ext.to_ascii_lowercase().as_str(), "ttf" | "otf" | "ttc") {
            continue;
        }
        if let Ok(bytes) = std::fs::read(&path) {
            ctx.collection
                .register_fonts(peniko::Blob::new(Arc::new(bytes)), None);
            *count += 1;
        }
    }
}

fn build_webizen_font_ctx() -> aether_native::FontContext {
    let mut ctx = aether_native::FontContext::new();
    let mut loaded = 0usize;
    for dir in state::vendor_font_dirs() {
        register_fonts_in_dir(&mut ctx, &dir, &mut loaded);
    }
    if loaded > 0 {
        eprintln!("Webizen Font Library: registered {loaded} vendor/user font files into FontContext");
    }
    ctx
}

fn build_webizen_window_icon() -> Option<aether_native::winit::icon::Icon> {
    let size = 32u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];
    let c = (size as f32 - 1.0) * 0.5;
    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32 - c) / c;
            let dy = (y as f32 - c) / c;
            let r = (dx * dx + dy * dy).sqrt();
            let idx = ((y * size + x) * 4) as usize;
            if r <= 0.96 {
                let ring = (r - 0.72).abs() < 0.09;
                let horiz = (dy.abs() < 0.09 && r < 0.74) || (dx.abs() < 0.09 && r < 0.74);
                let core = r < 0.24;
                if core || ring {
                    rgba[idx..idx + 4].copy_from_slice(&[56, 189, 248, 255]);
                } else if horiz {
                    rgba[idx..idx + 4].copy_from_slice(&[0, 230, 118, 220]);
                } else {
                    rgba[idx..idx + 4].copy_from_slice(&[12, 18, 34, 255]);
                }
            }
        }
    }
    aether_native::winit::icon::RgbaIcon::new(rgba, size, size)
        .ok()
        .map(Into::into)
}

fn root() -> Element {
    rsx! { App {} }
}

fn attach_parent_console_for_cli() {
    #[cfg(windows)]
    {
        #[link(name = "kernel32")]
        extern "system" {
            fn AttachConsole(dw_process_id: u32) -> i32;
        }
        const ATTACH_PARENT_PROCESS: u32 = 0xFFFF_FFFF;
        unsafe {
            let _ = AttachConsole(ATTACH_PARENT_PROCESS);
        }
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if !args.is_empty() || std::env::var("WEBIZEN_C1_SMOKE").ok().as_deref() == Some("1") {
        attach_parent_console_for_cli();
    }
    let smoke = std::env::var("WEBIZEN_C1_SMOKE").ok().as_deref() == Some("1");
    let session = DeviceSession::resolve();

    // Handle CLI subcommands:
    // 1. `webizen-os-shell update check|verify|upgrade|apply [candidate_path]` (C7 / KD-16)
    // 2. `webizen-os-shell package-dual-sku` (C6 Guest bundle + D5/F4 Debian Trixie overlay + A7 LICENSE-BOUNDARY)
    // 3. `webizen-os-shell uat [stage_filter]` (Automated live-window UAT button sweep)
    // 4. `webizen-os-shell uat-mcp` (MCP JSON-RPC 2.0 server over stdio)
    // 5. `webizen-os-shell uat-cmd <snapshot|press|input|stage|suite> ...` (CLI client to live window)
    if let Some(first) = args.first().map(|s| s.as_str()) {
        if first == "update" {
            let action = args
                .get(1)
                .and_then(|a| UpdateAction::parse(a))
                .unwrap_or(UpdateAction::Check);
            let candidate = args.get(2).map(PathBuf::from);
            let receipt = run_updater(&session.host, session.sku, action, candidate.as_deref());
            println!(
                "{}",
                serde_json::to_string_pretty(&receipt).unwrap_or_else(|_| receipt.detail)
            );
            std::process::exit(if receipt.ok { 0 } else { 1 });
        } else if first == "update-browser" {
            let target_ver = args.get(1).map(|s| s.as_str()).unwrap_or("0.1.1");
            match upgrade_browser_product_independent(&session.host, target_ver) {
                Ok(status) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&status).unwrap_or_default()
                    );
                    std::process::exit(0);
                }
                Err(e) => {
                    eprintln!("update-browser failed: {e}");
                    std::process::exit(1);
                }
            }
        } else if first == "package-client-installers" {
            let mut out_dir = None;
            let mut target_bin_dir = None;
            let mut idx = 1;
            while idx < args.len() {
                match args[idx].as_str() {
                    "--out-dir" if idx + 1 < args.len() => {
                        out_dir = Some(PathBuf::from(&args[idx + 1]));
                        idx += 2;
                    }
                    "--bin-dir" if idx + 1 < args.len() => {
                        target_bin_dir = Some(PathBuf::from(&args[idx + 1]));
                        idx += 2;
                    }
                    other if !other.starts_with('-') && out_dir.is_none() => {
                        out_dir = Some(PathBuf::from(other));
                        idx += 1;
                    }
                    _ => idx += 1,
                }
            }
            let config = ClientOsPackagingConfig {
                output_dir: out_dir.unwrap_or_else(|| default_client_os_dist_dir(&session.host)),
                compile_archives_and_setup: true,
                target_bin_dir,
            };
            match package_client_os_guest_installers(&session.host, &session.gpu, &config) {
                Ok(receipt) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&receipt).unwrap_or_default()
                    );
                    std::process::exit(0);
                }
                Err(e) => {
                    eprintln!("package-client-installers failed: {e}");
                    std::process::exit(1);
                }
            }
        } else if first == "package-dual-sku" || first == "--generate-delivery" {
            match generate_dual_sku_delivery_artifacts(&session.host, &session.gpu) {
                Ok(receipt) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&receipt).unwrap_or_default()
                    );
                    std::process::exit(0);
                }
                Err(e) => {
                    eprintln!("package-dual-sku failed: {e}");
                    std::process::exit(1);
                }
            }
        } else if first == "package-tri-target-deb" {
            match generate_tri_target_debian_suite(
                &session.host,
                &session.gpu,
                &session.host_stewardship,
            ) {
                Ok(receipt) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&receipt).unwrap_or_default()
                    );
                    std::process::exit(0);
                }
                Err(e) => {
                    eprintln!("package-tri-target-deb failed: {e}");
                    std::process::exit(1);
                }
            }
        } else if first == "uat-mcp" {
            uat::run_mcp_stdio_server();
            std::process::exit(0);
        } else if first == "uat-cmd" {
            let port: u16 = std::env::var("WEBIZEN_UAT_PORT")
                .ok()
                .and_then(|v| v.parse().ok())
                .unwrap_or(4249);
            let sub = args.get(1).map(|s| s.as_str()).unwrap_or("snapshot");
            let cmd = match sub {
                "press" | "click" => uat::UatCommand::PressButton {
                    target: args.get(2).cloned().unwrap_or_default(),
                },
                "input" => uat::UatCommand::SetInput {
                    target: args.get(2).cloned().unwrap_or_default(),
                    value: args.get(3).cloned().unwrap_or_default(),
                },
                "stage" => uat::UatCommand::SwitchStage {
                    stage: args.get(2).cloned().unwrap_or_else(|| "none".into()),
                },
                "suite" => uat::UatCommand::RunSuite {
                    stage_filter: args.get(2).cloned(),
                },
                _ => uat::UatCommand::Snapshot,
            };
            match uat::send_remote_uat_command(port, &cmd) {
                Ok(resp) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&resp).unwrap_or_default()
                    );
                    std::process::exit(if resp.ok { 0 } else { 1 });
                }
                Err(e) => {
                    eprintln!("uat-cmd failed: {e}");
                    std::process::exit(1);
                }
            }
        } else if first == "install-shortcuts" {
            let include_desktop = !args.iter().any(|a| a == "--no-desktop");
            let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("webizen-os-shell"));
            match install_guest_app_shortcuts(&session.host.storage, &exe, "en", include_desktop) {
                Ok(receipt) => {
                    println!(
                        "{}",
                        serde_json::to_string_pretty(&receipt).unwrap_or_default()
                    );
                    std::process::exit(0);
                }
                Err(e) => {
                    eprintln!("install-shortcuts failed: {e}");
                    std::process::exit(1);
                }
            }
        } else if first == "--app" {
            let slug = args.get(1).map(|s| s.as_str()).unwrap_or("setup");
            if let Some(app_kind) = GuestAppKind::parse_slug(slug) {
                if guest_ipc::try_forward_to_running_host(
                    &session.host.storage,
                    &GuestIpcCommand::OpenApp(app_kind),
                ) {
                    std::process::exit(0);
                }
                guest_ipc::set_startup_options(GuestStartupOptions {
                    initial_app: Some(app_kind),
                    background_only: true,
                });
            }
        } else if first == "--background" {
            guest_ipc::set_startup_options(GuestStartupOptions {
                initial_app: None,
                background_only: true,
            });
        } else if first == "uat" {
            std::env::set_var("WEBIZEN_UAT_AUTO", "1");
            for arg in args.iter().skip(1) {
                if arg == "--all-themes" {
                    std::env::set_var("WEBIZEN_UAT_ALL_THEMES", "1");
                } else if !arg.starts_with('-') {
                    std::env::set_var("WEBIZEN_UAT_STAGE", arg);
                }
            }
        }
    }

    let uat_auto = std::env::var("WEBIZEN_UAT_AUTO").ok().as_deref() == Some("1");
    if !smoke && !uat_auto {
        match session.host.ensure_daemon(session.sku) {
            Ok(h) => eprintln!(
                "C0 daemon: reachable={} port={} {}",
                h.status.reachable, h.status.port, h.status.detail
            ),
            Err(e) => {
                eprintln!("C0 daemon: {e} (Settings still lists identifiers and vault paths)")
            }
        }
    }
    let storage_dir = session.host.storage.clone();
    let _ = components::app_windows::init_guest_preferences_from_storage(&storage_dir);
    init_session(session);

    if !smoke && !uat_auto {
        guest_ipc::start_host_ipc_server(&storage_dir);
        if let Err(e) = tray::install() {
            eprintln!("C0 tray: {e}");
        }
    }

    let window_icon = build_webizen_window_icon();
    let mut win_attrs = aether_native::WindowAttributes::default()
        .with_title("Webizen OS-Shell")
        .with_surface_size(aether_native::LogicalSize::new(1360.0, 860.0))
        .with_decorations(false)
        .with_resizable(true);
    if let Some(icon) = window_icon {
        win_attrs = win_attrs.with_window_icon(Some(icon));
    }
    let cfg = aether_native::Config::new()
        .with_window_attributes(win_attrs)
        .with_font_ctx(build_webizen_font_ctx())
        .with_renderer_fallback(aether_native::RendererFallbackPolicy::CpuOnFailure);
    aether_native::try_launch_cfg(root, vec![], vec![Box::new(cfg)])
        .expect("Webizen OS-Shell native launch");

    if smoke {
        println!("C1 smoke: native window opened, Command Orb shell painted, process exited.");
    }
}
