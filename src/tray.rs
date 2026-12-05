// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND-4.0

//! Guest host-OS background system tray.
//!
//! Runs quietly in the Windows / macOS tray and opens individual Webizen apps
//! (`Browser`, `Hypermedia Library`, `Poet`, `Sanctuary`, `Setup`) in their own
//! standalone native OS windows, alongside a one-click External & AI Access (MCP)
//! kill switch and Desktop/Start Menu shortcut installer.

use aether_native::winit::window::Window;
use std::{
    cell::RefCell,
    collections::VecDeque,
    sync::{Arc, Mutex, Weak},
};
use tray_icon::menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, TrayIcon, TrayIconBuilder};
use webizen_ua_os::{GuestAppKind, UiLexicon};

use crate::components::app_windows::external_mcp_access_allowed;
use crate::components::auxiliary_windows::AuxiliaryKind;
use crate::state::VolumeStage;

thread_local! {
    static TRAY: RefCell<Option<TrayIcon>> = RefCell::new(None);
    static MCP_ITEM: RefCell<Option<MenuItem>> = RefCell::new(None);
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum TrayHostAction {
    ShowLauncher,
    OpenApp(GuestAppKind),
    ToggleExternalMcp,
    InstallShortcuts,
    Quit,
}

pub fn refresh_mcp_menu_label() {
    let lex = UiLexicon::embedded();
    let state_label = if external_mcp_access_allowed() {
        lex.label("urn:webizen:ui:privacy/allowed", "en")
    } else {
        lex.label("urn:webizen:ui:privacy/blocked", "en")
    };
    let text = format!(
        "{}: {}",
        lex.label("urn:webizen:ui:privacy/externalAccess", "en"),
        state_label
    );
    MCP_ITEM.with(|slot| {
        if let Some(item) = slot.borrow().as_ref() {
            item.set_text(text);
        }
    });
}

struct TrayActions {
    stage: Option<VolumeStage>,
    overlays: VecDeque<AuxiliaryKind>,
    host_actions: VecDeque<TrayHostAction>,
    window: Option<Weak<dyn Window>>,
}

static PENDING: Mutex<TrayActions> = Mutex::new(TrayActions {
    stage: None,
    overlays: VecDeque::new(),
    host_actions: VecDeque::new(),
    window: None,
});

pub(crate) fn bind_window(window: &Arc<dyn Window>) {
    let mut actions = PENDING.lock().unwrap_or_else(|error| error.into_inner());
    actions.window = Some(Arc::downgrade(window));
}

pub fn take_stage() -> Option<VolumeStage> {
    PENDING
        .lock()
        .ok()
        .and_then(|mut actions| actions.stage.take())
}

pub(crate) fn take_overlays() -> VecDeque<AuxiliaryKind> {
    PENDING
        .lock()
        .map(|mut actions| std::mem::take(&mut actions.overlays))
        .unwrap_or_default()
}

pub(crate) fn take_host_actions() -> VecDeque<TrayHostAction> {
    PENDING
        .lock()
        .map(|mut actions| std::mem::take(&mut actions.host_actions))
        .unwrap_or_default()
}

pub fn install() -> Result<(), String> {
    let lex = UiLexicon::embedded();
    let menu = Menu::new();
    let show_launcher = MenuItem::with_id(
        "show-launcher",
        lex.label("urn:webizen:ui:tray/showLauncher", "en"),
        true,
        None,
    );
    let browser = MenuItem::with_id(
        "app:browser",
        lex.label("urn:webizen:ui:app/browser", "en"),
        true,
        None,
    );
    let library = MenuItem::with_id(
        "app:library",
        lex.label("urn:webizen:ui:app/library", "en"),
        true,
        None,
    );
    let poet = MenuItem::with_id(
        "app:poet",
        lex.label("urn:webizen:ui:app/poet", "en"),
        true,
        None,
    );
    let sanctuary = MenuItem::with_id(
        "app:sanctuary",
        lex.label("urn:webizen:ui:app/sanctuary", "en"),
        true,
        None,
    );
    let setup = MenuItem::with_id(
        "app:setup",
        lex.label("urn:webizen:ui:app/setup", "en"),
        true,
        None,
    );
    let mcp_state = if external_mcp_access_allowed() {
        lex.label("urn:webizen:ui:privacy/allowed", "en")
    } else {
        lex.label("urn:webizen:ui:privacy/blocked", "en")
    };
    let toggle_mcp = MenuItem::with_id(
        "toggle-mcp",
        format!(
            "{}: {}",
            lex.label("urn:webizen:ui:privacy/externalAccess", "en"),
            mcp_state
        ),
        true,
        None,
    );
    let install_shortcuts = MenuItem::with_id(
        "install-shortcuts",
        lex.label("urn:webizen:ui:tray/installShortcuts", "en"),
        true,
        None,
    );
    let quit = MenuItem::with_id(
        "quit-webizen",
        lex.label("urn:webizen:ui:tray/quit", "en"),
        true,
        None,
    );

    menu.append(&show_launcher)
        .and_then(|_| menu.append(&PredefinedMenuItem::separator()))
        .and_then(|_| menu.append(&browser))
        .and_then(|_| menu.append(&library))
        .and_then(|_| menu.append(&poet))
        .and_then(|_| menu.append(&sanctuary))
        .and_then(|_| menu.append(&setup))
        .and_then(|_| menu.append(&PredefinedMenuItem::separator()))
        .and_then(|_| menu.append(&toggle_mcp))
        .and_then(|_| menu.append(&install_shortcuts))
        .and_then(|_| menu.append(&PredefinedMenuItem::separator()))
        .and_then(|_| menu.append(&quit))
        .map_err(|e| e.to_string())?;

    let icon = Icon::from_rgba(teal_icon_32(), 32, 32).map_err(|e| e.to_string())?;
    let tray = TrayIconBuilder::new()
        .with_tooltip("Webizen")
        .with_menu(Box::new(menu))
        .with_icon(icon)
        .with_menu_on_left_click(true)
        .build()
        .map_err(|e| e.to_string())?;
    TRAY.with(|slot| {
        *slot.borrow_mut() = Some(tray);
    });
    MCP_ITEM.with(|slot| {
        *slot.borrow_mut() = Some(toggle_mcp);
    });

    MenuEvent::set_event_handler(Some(move |event: MenuEvent| {
        let id = event.id.as_ref();
        let action = match id {
            "show-launcher" => Some(TrayHostAction::ShowLauncher),
            "toggle-mcp" => Some(TrayHostAction::ToggleExternalMcp),
            "install-shortcuts" => Some(TrayHostAction::InstallShortcuts),
            "quit-webizen" => Some(TrayHostAction::Quit),
            other => other
                .strip_prefix("app:")
                .and_then(GuestAppKind::parse_slug)
                .map(TrayHostAction::OpenApp),
        };
        let Some(action) = action else {
            return;
        };

        let window = {
            let Ok(mut actions) = PENDING.lock() else {
                return;
            };
            if actions.host_actions.len() < 16 {
                actions.host_actions.push_back(action);
            }
            actions.window.as_ref().and_then(Weak::upgrade)
        };
        if let Some(window) = window {
            window.request_redraw();
        }
    }));
    Ok(())
}

fn teal_icon_32() -> Vec<u8> {
    let mut px = vec![0u8; 32 * 32 * 4];
    for y in 0..32i32 {
        for x in 0..32i32 {
            let dx = x as f32 - 15.5;
            let dy = y as f32 - 15.5;
            let r = (dx * dx + dy * dy).sqrt();
            let i = ((y * 32 + x) * 4) as usize;
            if r <= 13.5 {
                let (cr, cg, cb) = if (9.0..=11.5).contains(&r) || r <= 4.0 {
                    (47, 224, 200)
                } else {
                    (15, 29, 38)
                };
                px[i] = cr;
                px[i + 1] = cg;
                px[i + 2] = cb;
                px[i + 3] = 255;
            }
        }
    }
    px
}
