// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND-4.0

//! Single-instance background host IPC for Windows / macOS Guest Shell.
//!
//! When a user clicks a Desktop or Start Menu shortcut (`webizen-os-shell --app browser`),
//! this module checks if a background Webizen host is already running on loopback.
//! If so, it forwards the authenticated open-window command and exits immediately;
//! otherwise the process boots as the background host and opens the requested app window.

use std::collections::VecDeque;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};
use std::thread;
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use webizen_ua_os::GuestAppKind;

pub const DEFAULT_GUEST_IPC_PORT: u16 = 4251;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuestIpcCommand {
    OpenApp(GuestAppKind),
    ShowLauncher,
    Quit,
}

#[derive(Clone, Debug, Default)]
pub struct GuestStartupOptions {
    pub initial_app: Option<GuestAppKind>,
    pub background_only: bool,
}

static QUEUE: OnceLock<Mutex<VecDeque<GuestIpcCommand>>> = OnceLock::new();
static WAKE_CB: OnceLock<Mutex<Option<Arc<dyn Fn() + Send + Sync>>>> = OnceLock::new();
static STARTUP_OPTS: OnceLock<GuestStartupOptions> = OnceLock::new();

pub fn set_startup_options(opts: GuestStartupOptions) {
    let _ = STARTUP_OPTS.set(opts);
}

pub fn startup_options() -> GuestStartupOptions {
    STARTUP_OPTS.get().cloned().unwrap_or_default()
}

pub fn ipc_port() -> u16 {
    std::env::var("WEBIZEN_GUEST_IPC_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(DEFAULT_GUEST_IPC_PORT)
}

fn token_path(storage_dir: &Path) -> PathBuf {
    storage_dir.join("guest-ipc.token")
}

fn generate_local_token() -> String {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let pid = std::process::id();
    format!("wzn-{pid:x}-{nanos:x}")
}

/// Attempts to forward a command to an already-running background Webizen host.
/// Returns `true` if the running host accepted the command.
pub fn try_forward_to_running_host(storage_dir: &Path, cmd: &GuestIpcCommand) -> bool {
    let Ok(token) = fs::read_to_string(token_path(storage_dir)) else {
        return false;
    };
    let token = token.trim();
    if token.is_empty() {
        return false;
    }
    let addr = format!("127.0.0.1:{}", ipc_port());
    let Ok(mut stream) = TcpStream::connect_timeout(
        &addr.parse().unwrap(),
        Duration::from_millis(250),
    ) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(400)));
    let _ = stream.set_write_timeout(Some(Duration::from_millis(400)));
    let verb = match cmd {
        GuestIpcCommand::OpenApp(app) => format!("OPEN {}", app.slug()),
        GuestIpcCommand::ShowLauncher => "LAUNCHER".to_string(),
        GuestIpcCommand::Quit => "QUIT".to_string(),
    };
    if writeln!(stream, "{token} {verb}").is_err() {
        return false;
    }
    let mut reply = String::new();
    let mut reader = BufReader::new(stream);
    reader.read_line(&mut reply).is_ok() && reply.trim() == "OK"
}

pub fn bind_wake_callback<F: Fn() + Send + Sync + 'static>(cb: F) {
    let slot = WAKE_CB.get_or_init(|| Mutex::new(None));
    if let Ok(mut guard) = slot.lock() {
        *guard = Some(Arc::new(cb));
    }
}

pub fn enqueue_command(cmd: GuestIpcCommand) {
    let q = QUEUE.get_or_init(|| Mutex::new(VecDeque::new()));
    if let Ok(mut guard) = q.lock() {
        if guard.len() < 32 {
            guard.push_back(cmd);
        }
    }
    if let Some(slot) = WAKE_CB.get() {
        if let Ok(guard) = slot.lock() {
            if let Some(cb) = guard.as_ref() {
                cb();
            }
        }
    }
}

pub fn drain_commands() -> Vec<GuestIpcCommand> {
    let q = QUEUE.get_or_init(|| Mutex::new(VecDeque::new()));
    q.lock()
        .map(|mut guard| guard.drain(..).collect())
        .unwrap_or_default()
}

/// Starts the single-instance loopback listener for the running background host.
pub fn start_host_ipc_server(storage_dir: &Path) {
    let addr = format!("127.0.0.1:{}", ipc_port());
    let Ok(listener) = TcpListener::bind(&addr) else {
        return;
    };
    let token = generate_local_token();
    let _ = fs::create_dir_all(storage_dir);
    let _ = fs::write(token_path(storage_dir), &token);

    thread::spawn(move || {
        for stream in listener.incoming().flatten() {
            let _ = stream.set_read_timeout(Some(Duration::from_millis(500)));
            let mut reader = BufReader::new(stream);
            let mut line = String::new();
            if reader.read_line(&mut line).is_ok() {
                let parts: Vec<&str> = line.trim().split_whitespace().collect();
                if parts.first().copied() == Some(token.as_str()) {
                    let cmd = match (parts.get(1).copied(), parts.get(2).copied()) {
                        (Some("OPEN"), Some(slug)) => {
                            GuestAppKind::parse_slug(slug).map(GuestIpcCommand::OpenApp)
                        }
                        (Some("LAUNCHER"), _) => Some(GuestIpcCommand::ShowLauncher),
                        (Some("QUIT"), _) => Some(GuestIpcCommand::Quit),
                        _ => None,
                    };
                    if let Some(cmd) = cmd {
                        enqueue_command(cmd);
                        let mut writer = reader.into_inner();
                        let _ = writeln!(writer, "OK");
                    }
                }
            }
        }
    });
}
