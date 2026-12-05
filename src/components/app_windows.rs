// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND-4.0

//! Standalone native OS windows for Windows / macOS Guest Shell apps.
//!
//! Each Webizen app (`Browser`, `Hypermedia Library`, `Poet`, `Sanctuary`,
//! `Webizen Setup`, `Talk`, `Mail`, `WellFair`, `Settings`) opens in its own
//! independent native Etalon window via `aether_native::NativeAppHandle`, with
//! ontology-backed multilingual labels (`UiLexicon`), `data-concept` semantic
//! markup, persisted `GuestPreferences`, and real QualiaDB NLP library indexing.

use crate::components::holo_glyph::{HoloGlyphIcon, HoloGlyphKind};
use crate::components::viewports::Holo10dViewport;
use crate::components::volumes::{
    communications::{MailVolume, TalkVolume},
    poet_synth::PoetSynthVolume,
    settings::SettingsVolume,
    wellfair::WellfairVolume,
};
use crate::state::ShellState;
use aether::{aether_core::VirtualDom, prelude::*};
use aether_native::{
    winit::{
        event::WindowEvent,
        window::{Window, WindowId},
    },
    Config, LogicalSize, NativeAppHandle, RendererFallbackPolicy, WindowAttributes,
    WindowClosePolicy,
};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::{
    atomic::{AtomicBool, Ordering},
    Arc, Mutex,
};
use webizen_ua_os::{
    generate_recovery_phrase_words, install_guest_app_shortcuts, load_guest_preferences,
    save_guest_preferences, GuestAppKind, GuestPreferences, SemanticAssetEntry, UiLexicon,
};

const EMBEDDED_SHELL_CSS: &str = include_str!("../../assets/shell.css");

const STANDALONE_WINDOW_CSS: &str = r#"
.standalone-shell {
  min-height: 100vh;
  display: flex;
  flex-direction: column;
  background: radial-gradient(circle at 12% 0%, rgba(56, 214, 196, 0.16), transparent 44%),
              radial-gradient(circle at 92% 8%, rgba(108, 166, 255, 0.14), transparent 42%),
              #0d151d;
  color: #eef5f7;
}
.standalone-shell.high-contrast {
  background: #080c10;
  color: #ffffff;
}
.standalone-header {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.9em;
  padding: 0.7em 1.2em;
  background: rgba(18, 28, 38, 0.88);
  border-bottom: 1px solid rgba(255, 255, 255, 0.10);
}
.standalone-brand {
  display: flex;
  align-items: center;
  gap: 0.75em;
}
.standalone-brand h1 {
  margin: 0;
  font-size: 1.06em;
  font-weight: 600;
  letter-spacing: 0.01em;
}
.standalone-brand small {
  color: #9bb1bf;
  font-size: 0.82em;
  display: block;
}
.standalone-body {
  flex: 1;
  padding: 1.1em 1.3em;
  overflow: auto;
}
.setup-grid {
  display: grid;
  grid-template-columns: minmax(175px, 14.5em) 1fr;
  gap: 1.2em;
  align-items: start;
}
.setup-nav {
  display: flex;
  flex-direction: column;
  gap: 0.45em;
  padding: 0.9em;
  border-radius: 14px;
  background: rgba(20, 32, 43, 0.80);
  border: 1px solid rgba(255, 255, 255, 0.10);
}
.setup-step-btn {
  display: flex;
  align-items: center;
  gap: 0.65em;
  padding: 0.65em 0.85em;
  border-radius: 10px;
  border: 1px solid transparent;
  background: transparent;
  color: #9eb4c2;
  text-align: left;
  cursor: pointer;
  font-size: 0.94em;
}
.setup-step-btn.active {
  background: rgba(56, 214, 196, 0.15);
  border-color: rgba(56, 214, 196, 0.44);
  color: #eef5f7;
  font-weight: 600;
}
.setup-panel {
  display: flex;
  flex-direction: column;
  gap: 0.85em;
  padding: 1.25em 1.4em;
  border-radius: 16px;
  background: rgba(20, 32, 43, 0.84);
  border: 1px solid rgba(255, 255, 255, 0.12);
}
.setup-card {
  display: flex;
  flex-wrap: wrap;
  align-items: center;
  justify-content: space-between;
  gap: 0.8em;
  padding: 0.85em 1em;
  border-radius: 12px;
  background: rgba(14, 23, 31, 0.78);
  border: 1px solid rgba(255, 255, 255, 0.09);
}
.setup-card h4 { margin: 0 0 0.2em; font-size: 0.98em; }
.setup-card p { margin: 0; color: #9eb4c2; font-size: 0.86em; }
.setup-actions {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5em;
  align-items: center;
}
.setup-footer {
  display: flex;
  justify-content: space-between;
  align-items: center;
  padding-top: 0.85em;
  border-top: 1px solid rgba(255, 255, 255, 0.10);
}
.phrase-grid {
  display: grid;
  grid-template-columns: repeat(4, minmax(0, 1fr));
  gap: 0.5em;
}
.phrase-word {
  padding: 0.5em 0.7em;
  border-radius: 8px;
  background: rgba(12, 20, 28, 0.88);
  border: 1px solid rgba(56, 214, 196, 0.28);
  font-size: 0.9em;
}
.lib-three-pane {
  display: grid;
  grid-template-columns: minmax(170px, 13.5em) 1fr minmax(250px, 19em);
  gap: 1em;
  align-items: start;
}
.lib-pane {
  padding: 0.95em;
  border-radius: 14px;
  background: rgba(20, 32, 43, 0.82);
  border: 1px solid rgba(255, 255, 255, 0.10);
}
.lib-cards {
  display: grid;
  grid-template-columns: repeat(auto-fill, minmax(185px, 1fr));
  gap: 0.8em;
  margin-top: 0.85em;
}
.lib-card {
  text-align: left;
  padding: 0.9em;
  border-radius: 12px;
  background: rgba(14, 23, 31, 0.84);
  border: 1px solid rgba(255, 255, 255, 0.10);
  color: inherit;
  cursor: pointer;
}
.lib-card.selected {
  border-color: rgba(56, 214, 196, 0.72);
  background: rgba(56, 214, 196, 0.10);
}
.lib-card h4 { margin: 0 0 0.3em; font-size: 0.95em; }
.lib-card small { color: #9eb4c2; font-size: 0.82em; display: block; }
.chip-list {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4em;
  margin: 0.5em 0 0.9em;
}
.chip {
  padding: 0.25em 0.65em;
  border-radius: 999px;
  font-size: 0.8em;
  background: rgba(56, 214, 196, 0.14);
  border: 1px solid rgba(56, 214, 196, 0.35);
  color: #bceee8;
}
.browser-tab-strip {
  display: flex;
  flex-wrap: wrap;
  gap: 0.4em;
  margin-bottom: 0.75em;
}
.browser-bar-row {
  display: flex;
  flex-wrap: wrap;
  gap: 0.5em;
  align-items: center;
  margin-bottom: 0.9em;
}
.browser-surface {
  padding: 1.4em 1.6em;
  border-radius: 14px;
  background: rgba(16, 26, 36, 0.86);
  border: 1px solid rgba(255, 255, 255, 0.10);
  min-height: 24em;
}
"#;

/// Global External & AI Tool Access (MCP) kill switch — defaults to `false` (Blocked).
static EXTERNAL_MCP_ALLOWED: AtomicBool = AtomicBool::new(false);

pub fn init_guest_preferences_from_storage(storage_dir: &Path) -> GuestPreferences {
    let prefs = load_guest_preferences(storage_dir);
    EXTERNAL_MCP_ALLOWED.store(prefs.external_mcp_allowed, Ordering::Release);
    prefs
}

pub fn external_mcp_access_allowed() -> bool {
    EXTERNAL_MCP_ALLOWED.load(Ordering::Acquire)
}

pub fn set_external_mcp_access_allowed(allowed: bool) {
    EXTERNAL_MCP_ALLOWED.store(allowed, Ordering::Release);
    if let Some(sess) = crate::state::session() {
        let mut prefs = load_guest_preferences(&sess.host.storage);
        prefs.external_mcp_allowed = allowed;
        let _ = save_guest_preferences(&sess.host.storage, &prefs);
    }
}

pub fn toggle_external_mcp_access() -> bool {
    let next = !external_mcp_access_allowed();
    set_external_mcp_access_allowed(next);
    next
}

pub fn current_saved_locale() -> String {
    crate::state::session()
        .map(|s| load_guest_preferences(&s.host.storage).locale)
        .unwrap_or_else(|| "en".to_string())
}

/// Loads `assets/shell.css` from disk when `WEBIZEN_DEV_CSS=1` so CSS/layout can
/// be iterated live without recompiling Rust.
pub fn resolve_shell_css() -> String {
    if std::env::var("WEBIZEN_DEV_CSS").ok().as_deref() == Some("1") {
        let candidates = [
            std::path::PathBuf::from("assets/shell.css"),
            std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("assets/shell.css"),
        ];
        for path in candidates {
            if let Ok(text) = std::fs::read_to_string(&path) {
                return text;
            }
        }
    }
    EMBEDDED_SHELL_CSS.to_string()
}

struct OpenAppWindow {
    id: WindowId,
    handle: Arc<dyn Window>,
}

#[derive(Clone, Default)]
pub struct GuestAppWindowManager {
    inner: Arc<Mutex<BTreeMap<GuestAppKind, OpenAppWindow>>>,
}

impl GuestAppWindowManager {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn open_or_focus(&self, app: &NativeAppHandle, kind: GuestAppKind, locale: &str) {
        if let Ok(guard) = self.inner.lock() {
            if let Some(existing) = guard.get(&kind) {
                app.set_window_visible(existing.id, true);
                existing.handle.focus_window();
                existing.handle.request_redraw();
                return;
            }
        }

        let lex = UiLexicon::embedded();
        let title = lex.label(kind.concept_iri(), locale).to_string();
        let (width, height) = kind.default_window_size();
        let cfg = Config::new()
            .with_close_policy(WindowClosePolicy::CloseAndDrop)
            .with_renderer_fallback(RendererFallbackPolicy::CpuOnFailure)
            .with_window_attributes(
                WindowAttributes::default()
                    .with_title(title)
                    .with_surface_size(LogicalSize::new(width, height)),
            );

        app.open_window(
            VirtualDom::new_with_props(
                standalone_app_root,
                StandaloneAppProps {
                    kind,
                    locale: locale.to_string(),
                    manager: self.clone(),
                },
            ),
            cfg,
        );
    }

    fn register(&self, kind: GuestAppKind, window: Arc<dyn Window>) {
        if let Ok(mut guard) = self.inner.lock() {
            guard.insert(
                kind,
                OpenAppWindow {
                    id: window.id(),
                    handle: window,
                },
            );
        }
    }

    fn unregister(&self, kind: GuestAppKind, id: WindowId) {
        if let Ok(mut guard) = self.inner.lock() {
            if guard.get(&kind).is_some_and(|w| w.id == id) {
                guard.remove(&kind);
            }
        }
    }
}

#[derive(Clone, Props)]
struct StandaloneAppProps {
    kind: GuestAppKind,
    locale: String,
    manager: GuestAppWindowManager,
}

impl PartialEq for StandaloneAppProps {
    fn eq(&self, other: &Self) -> bool {
        self.kind == other.kind && self.locale == other.locale
    }
}

fn glyph_for_app(kind: GuestAppKind) -> HoloGlyphKind {
    match kind {
        GuestAppKind::Browser => HoloGlyphKind::BrowserGlobe10d,
        GuestAppKind::Library => HoloGlyphKind::LibraryTesseract,
        GuestAppKind::Poet => HoloGlyphKind::PoetQuillMobius,
        GuestAppKind::Sanctuary => HoloGlyphKind::KeepVaultShield,
        GuestAppKind::Setup => HoloGlyphKind::CommandOrb,
        GuestAppKind::Talk => HoloGlyphKind::TalkWave,
        GuestAppKind::Mail => HoloGlyphKind::MailToroid,
        GuestAppKind::Wellfair => HoloGlyphKind::WellfairHeartDyad,
        GuestAppKind::Settings => HoloGlyphKind::SettingsGearHarmonic,
    }
}

fn persist_prefs(prefs: &GuestPreferences) {
    if let Some(sess) = crate::state::session() {
        let _ = save_guest_preferences(&sess.host.storage, prefs);
    }
}

#[component]
fn standalone_app_root(props: StandaloneAppProps) -> Element {
    let window = aether_native::use_window();
    let kind = props.kind;
    let manager = props.manager.clone();
    let initial_prefs = crate::state::session()
        .map(|s| load_guest_preferences(&s.host.storage))
        .unwrap_or_else(|| GuestPreferences {
            locale: props.locale.clone(),
            ..GuestPreferences::default()
        });
    let mut prefs = use_signal(move || initial_prefs);
    let state = use_signal(ShellState::default);

    use_hook({
        let window = window.clone();
        let manager = manager.clone();
        move || {
            manager.register(kind, window);
        }
    });

    aether_native::use_window_event({
        let window_id = window.id();
        let manager = manager.clone();
        move |event, _| {
            if matches!(event, WindowEvent::CloseRequested | WindowEvent::Destroyed) {
                manager.unregister(kind, window_id);
            }
        }
    });

    let lex = UiLexicon::embedded();
    let p = prefs.read().clone();
    let current_locale = p.locale.clone();
    let title = lex.label(kind.concept_iri(), &current_locale).to_string();
    let subtitle = lex
        .definition(kind.concept_iri(), &current_locale)
        .unwrap_or("")
        .to_string();
    let shell_css = resolve_shell_css();
    let _ = aether_native::set_document_zoom(f32::from(p.ui_scale_percent.clamp(85, 175)) / 100.0);
    let mcp_allowed = external_mcp_access_allowed();
    let mcp_label = if mcp_allowed {
        lex.label("urn:webizen:ui:privacy/allowed", &current_locale)
            .to_string()
    } else {
        lex.label("urn:webizen:ui:privacy/blocked", &current_locale)
            .to_string()
    };
    let root_cls = if p.high_contrast {
        "standalone-shell high-contrast"
    } else {
        "standalone-shell"
    };

    rsx! {
        style { "{shell_css}\n{STANDALONE_WINDOW_CSS}" }
        div {
            class: "{root_cls}",
            lang: "{current_locale}",
            "data-concept": "{kind.concept_iri()}",
            header {
                class: "standalone-header",
                div {
                    class: "standalone-brand",
                    HoloGlyphIcon {
                        kind: glyph_for_app(kind),
                        active: true,
                        animating: !state.read().reduced_motion,
                        omega: 0.72,
                        high_contrast: p.high_contrast,
                    }
                    div {
                        h1 { "{title}" }
                        if !subtitle.is_empty() {
                            small { "{subtitle}" }
                        }
                    }
                }
                div {
                    class: "setup-actions",
                    button {
                        r#type: "button",
                        class: "ribbon-btn",
                        "data-concept": "urn:webizen:ui:privacy/externalAccess",
                        onclick: move |_| {
                            let next = toggle_external_mcp_access();
                            prefs.write().external_mcp_allowed = next;
                            crate::tray::refresh_mcp_menu_label();
                        },
                        "External & AI: {mcp_label}"
                    }
                }
            }
            main {
                class: "standalone-body",
                match kind {
                    GuestAppKind::Setup => rsx! { SetupWizardView { prefs } },
                    GuestAppKind::Library => rsx! { HypermediaLibraryView { state, prefs } },
                    GuestAppKind::Browser => rsx! { StandaloneBrowserView { state, prefs } },
                    GuestAppKind::Poet => rsx! { PoetSynthVolume { state } },
                    GuestAppKind::Sanctuary => rsx! { StandaloneSanctuaryView { state, prefs } },
                    GuestAppKind::Talk => rsx! { TalkVolume { state } },
                    GuestAppKind::Mail => rsx! { MailVolume { state } },
                    GuestAppKind::Wellfair => rsx! { WellfairVolume { state } },
                    GuestAppKind::Settings => rsx! { SettingsVolume { state } },
                }
            }
        }
    }
}

#[component]
fn SetupWizardView(mut prefs: Signal<GuestPreferences>) -> Element {
    let mut step = use_signal(|| 0usize);
    let mut shortcut_notice = use_signal(String::new);
    let mut passcode_input = use_signal(String::new);
    let mut passcode_notice = use_signal(String::new);
    let recovery_words = use_hook(|| generate_recovery_phrase_words("webizen-guest-setup"));

    let lex = UiLexicon::embedded();
    let p = prefs.read().clone();
    let lang = p.locale.clone();
    let current_step = step();
    let mcp_allowed = external_mcp_access_allowed();

    let steps = [
        ("urn:webizen:ui:setup/step/comfort", 0usize),
        ("urn:webizen:ui:setup/step/environment", 1usize),
        ("urn:webizen:ui:setup/step/backup", 2usize),
        ("urn:webizen:ui:setup/step/privacy", 3usize),
    ];
    let lbl_shortcuts = lex
        .label("urn:webizen:ui:tray/installShortcuts", &lang)
        .to_string();
    let lbl_ext_access = lex
        .label("urn:webizen:ui:privacy/externalAccess", &lang)
        .to_string();
    let lbl_allowed = lex.label("urn:webizen:ui:privacy/allowed", &lang).to_string();
    let lbl_blocked = lex.label("urn:webizen:ui:privacy/blocked", &lang).to_string();
    let lbl_back = lex.label("urn:webizen:ui:action/back", &lang).to_string();
    let lbl_continue = lex
        .label("urn:webizen:ui:action/continue", &lang)
        .to_string();
    let lbl_finish = lex.label("urn:webizen:ui:action/finish", &lang).to_string();

    rsx! {
        div {
            class: "setup-grid",
            lang: "{lang}",
            nav {
                class: "setup-nav",
                for (iri, idx) in steps {
                    button {
                        key: "{iri}",
                        r#type: "button",
                        class: if current_step == idx { "setup-step-btn active" } else { "setup-step-btn" },
                        "data-concept": "{iri}",
                        onclick: move |_| step.set(idx),
                        "{idx + 1}. {lex.label(iri, &lang)}"
                    }
                }
            }
            section {
                class: "setup-panel",
                if current_step == 0 {
                    h2 { "Choose your language and reading comfort" }
                    div {
                        class: "setup-card",
                        div {
                            h4 { "Language" }
                            p { "Labels resolve from the Webizen language ontology and save automatically." }
                        }
                        div {
                            class: "setup-actions",
                            for (code, name) in [("en", "English"), ("es", "Español"), ("fr", "Français"), ("ja", "日本語")] {
                                button {
                                    key: "{code}",
                                    r#type: "button",
                                    class: if lang == code { "sanctum-issue" } else { "ribbon-btn" },
                                    onclick: move |_| {
                                        prefs.write().locale = code.to_string();
                                        persist_prefs(&prefs.read());
                                    },
                                    "{name}"
                                }
                            }
                        }
                    }
                    div {
                        class: "setup-card",
                        div {
                            h4 { "Text Size" }
                            p { "Applies across all Webizen windows and saves for next time." }
                        }
                        div {
                            class: "setup-actions",
                            for (pct, label) in [(100u16, "Standard"), (115u16, "Large"), (130u16, "Extra Large")] {
                                button {
                                    key: "{pct}",
                                    r#type: "button",
                                    class: if p.ui_scale_percent == pct { "sanctum-issue" } else { "ribbon-btn" },
                                    onclick: move |_| {
                                        prefs.write().ui_scale_percent = pct;
                                        persist_prefs(&prefs.read());
                                    },
                                    "{label}"
                                }
                            }
                        }
                    }
                    div {
                        class: "setup-card",
                        div {
                            h4 { "High Contrast" }
                            p { "Clearer borders and brighter text for comfortable reading." }
                        }
                        button {
                            r#type: "button",
                            class: if p.high_contrast { "sanctum-issue" } else { "ribbon-btn" },
                            onclick: move |_| {
                                let next = !prefs.read().high_contrast;
                                prefs.write().high_contrast = next;
                                persist_prefs(&prefs.read());
                            },
                            if p.high_contrast { "On" } else { "Off" }
                        }
                    }
                } else if current_step == 1 {
                    h2 { "Your Computer & App Icons" }
                    div {
                        class: "setup-card",
                        div {
                            h4 { "Where your library is kept" }
                            p { "{p.local_library_dir}" }
                        }
                        span { "Saved on this computer" }
                    }
                    div {
                        class: "setup-card",
                        div {
                            h4 { "Desktop & Start Menu Icons" }
                            p { "Give Browser, Hypermedia Library, Poet, Sanctuary, and Setup their own icons." }
                        }
                        button {
                            r#type: "button",
                            class: "sanctum-issue",
                            "data-concept": "urn:webizen:ui:tray/installShortcuts",
                            onclick: move |_| {
                                if let (Some(sess), Ok(exe)) = (crate::state::session(), std::env::current_exe()) {
                                    let current_lang = prefs.read().locale.clone();
                                    match install_guest_app_shortcuts(&sess.host.storage, &exe, &current_lang, true) {
                                        Ok(receipt) => {
                                            prefs.write().shortcuts_installed = true;
                                            persist_prefs(&prefs.read());
                                            shortcut_notice.set(format!(
                                                "Created {} app icons in {}",
                                                receipt.installed.len(),
                                                receipt.icons_dir.display()
                                            ));
                                        }
                                        Err(e) => shortcut_notice.set(format!("Could not create shortcuts: {e}")),
                                    }
                                }
                            },
                            "{lbl_shortcuts}"
                        }
                    }
                    if !shortcut_notice().is_empty() {
                        p { "{shortcut_notice()}" }
                    }
                } else if current_step == 2 {
                    h2 { "Passcode & Recovery Words" }
                    div {
                        class: "setup-card",
                        div {
                            h4 { "Unlock Passcode" }
                            p {
                                if p.has_passcode() {
                                    "Passcode saved securely on this computer. Enter a new one to replace it."
                                } else {
                                    "Used to unlock your private Sanctuary on this computer (8+ characters)."
                                }
                            }
                        }
                        div {
                            class: "setup-actions",
                            input {
                                class: "input-field",
                                r#type: "password",
                                placeholder: "Choose a passcode (8+ characters)…",
                                value: "{passcode_input}",
                                oninput: move |e| passcode_input.set(e.value()),
                            }
                            button {
                                r#type: "button",
                                class: "sanctum-issue",
                                onclick: move |_| {
                                    let candidate = passcode_input();
                                    let mut guard = prefs.write();
                                    match guard.set_passcode(&candidate) {
                                        Ok(()) => {
                                            persist_prefs(&guard);
                                            passcode_input.set(String::new());
                                            passcode_notice.set("Passcode saved securely.".into());
                                        }
                                        Err(err) => passcode_notice.set(err),
                                    }
                                },
                                "Save Passcode"
                            }
                        }
                    }
                    if !passcode_notice().is_empty() {
                        p { "{passcode_notice()}" }
                    }
                    div {
                        class: "phrase-grid",
                        for (idx, word) in recovery_words.iter().enumerate() {
                            div {
                                key: "{idx}",
                                class: "phrase-word",
                                "{idx + 1}. {word}"
                            }
                        }
                    }
                    div {
                        class: "setup-card",
                        div {
                            h4 { "Paper Backup Confirmation" }
                            p { "Write these 12 words down and store them offline." }
                        }
                        button {
                            r#type: "button",
                            class: if p.recovery_phrase_acknowledged { "sanctum-issue" } else { "ribbon-btn" },
                            onclick: move |_| {
                                let next = !prefs.read().recovery_phrase_acknowledged;
                                prefs.write().recovery_phrase_acknowledged = next;
                                persist_prefs(&prefs.read());
                            },
                            if p.recovery_phrase_acknowledged { "Saved Safely ✓" } else { "I Wrote These Down" }
                        }
                    }
                } else {
                    h2 { "Connections & Privacy" }
                    div {
                        class: "setup-card",
                        "data-concept": "urn:webizen:ui:privacy/externalAccess",
                        div {
                            h4 { "{lbl_ext_access}" }
                            p {
                                if mcp_allowed {
                                    "Allowed when you approve them. Turn off anytime from the tray icon."
                                } else {
                                    "Blocked. No external apps or AI assistants can read or control Webizen."
                                }
                            }
                        }
                        button {
                            r#type: "button",
                            class: if mcp_allowed { "ribbon-btn" } else { "sanctum-issue" },
                            onclick: move |_| {
                                let next = toggle_external_mcp_access();
                                prefs.write().external_mcp_allowed = next;
                                crate::tray::refresh_mcp_menu_label();
                            },
                            if mcp_allowed { "{lbl_allowed}" } else { "{lbl_blocked}" }
                        }
                    }
                    div {
                        class: "setup-card",
                        div {
                            h4 { "Find Your Other Devices on Home Wi-Fi" }
                            p { "Off by default. Turn on only if you want to sync on your home network." }
                        }
                        button {
                            r#type: "button",
                            class: if p.lan_discovery_enabled { "sanctum-issue" } else { "ribbon-btn" },
                            onclick: move |_| {
                                let next = !prefs.read().lan_discovery_enabled;
                                prefs.write().lan_discovery_enabled = next;
                                persist_prefs(&prefs.read());
                            },
                            if p.lan_discovery_enabled { "On" } else { "Off" }
                        }
                    }
                }
                div {
                    class: "setup-footer",
                    button {
                        r#type: "button",
                        class: "ribbon-btn",
                        disabled: current_step == 0,
                        onclick: move |_| {
                            if current_step > 0 {
                                step.set(current_step - 1);
                            }
                        },
                        "{lbl_back}"
                    }
                    span { "{current_step + 1} / 4" }
                    button {
                        r#type: "button",
                        class: "sanctum-issue",
                        onclick: move |_| {
                            if current_step < 3 {
                                step.set(current_step + 1);
                            } else {
                                prefs.write().setup_completed = true;
                                persist_prefs(&prefs.read());
                                crate::guest_ipc::enqueue_command(
                                    crate::guest_ipc::GuestIpcCommand::OpenApp(GuestAppKind::Library),
                                );
                            }
                        },
                        if current_step < 3 { "{lbl_continue}" } else { "{lbl_finish}" }
                    }
                }
            }
        }
    }
}

#[component]
fn HypermediaLibraryView(mut state: Signal<ShellState>, prefs: Signal<GuestPreferences>) -> Element {
    let mut filter_kind = use_signal(|| "all".to_string());
    let mut query = use_signal(String::new);
    let mut add_open = use_signal(|| false);
    let mut new_title = use_signal(String::new);
    let mut new_body = use_signal(String::new);
    let mut selected_uri = use_signal(String::new);

    let lex = UiLexicon::embedded();
    let lang = prefs.read().locale.clone();
    let lbl_collections = lex.label("urn:webizen:ui:library/collections", &lang).to_string();
    let lbl_all = lex.label("urn:webizen:ui:library/all", &lang).to_string();
    let lbl_docs = lex.label("urn:webizen:ui:library/docs", &lang).to_string();
    let lbl_models = lex.label("urn:webizen:ui:library/models", &lang).to_string();
    let lbl_private = lex.label("urn:webizen:ui:library/private", &lang).to_string();
    let lbl_add = lex.label("urn:webizen:ui:library/addItem", &lang).to_string();
    let lbl_found = lex.label("urn:webizen:ui:library/foundInItem", &lang).to_string();

    let all_entries: Vec<SemanticAssetEntry> = state.read().semantic_fs.entries.clone();
    let q = query().to_ascii_lowercase();
    let kind = filter_kind();
    let filtered: Vec<SemanticAssetEntry> = all_entries
        .iter()
        .filter(|e| match kind.as_str() {
            "docs" => !e.media_type.contains("10d") && !e.media_type.contains("hmc"),
            "3d" => e.media_type.contains("10d") || e.media_type.contains("hmc") || e.asset_uri.ends_with(".10d"),
            "private" => e.section == "private" || e.section == "secret",
            _ => true,
        })
        .filter(|e| {
            q.is_empty()
                || e.title.to_ascii_lowercase().contains(&q)
                || e.excerpt.to_ascii_lowercase().contains(&q)
                || e.topics.iter().any(|t| t.to_ascii_lowercase().contains(&q))
                || e.depicts.iter().any(|d| d.to_ascii_lowercase().contains(&q))
        })
        .cloned()
        .collect();

    let mut topic_chips: Vec<String> = Vec::new();
    for entry in &all_entries {
        for topic in &entry.topics {
            if !topic_chips.contains(topic) && topic_chips.len() < 10 {
                topic_chips.push(topic.clone());
            }
        }
    }

    let active_entry = filtered
        .iter()
        .find(|e| e.asset_uri == selected_uri())
        .or_else(|| filtered.first())
        .cloned();

    let is_3d_selected = active_entry.as_ref().is_some_and(|e| {
        e.media_type.contains("10d")
            || e.media_type.contains("holo")
            || e.asset_uri.to_ascii_lowercase().ends_with(".10d")
    });

    rsx! {
        div {
            class: "lib-three-pane",
            aside {
                class: "lib-pane",
                h4 { "data-concept": "urn:webizen:ui:library/collections", "{lbl_collections}" }
                div {
                    class: "setup-nav",
                    button {
                        r#type: "button",
                        class: if kind == "all" { "setup-step-btn active" } else { "setup-step-btn" },
                        onclick: move |_| filter_kind.set("all".into()),
                        "{lbl_all} ({all_entries.len()})"
                    }
                    button {
                        r#type: "button",
                        class: if kind == "docs" { "setup-step-btn active" } else { "setup-step-btn" },
                        onclick: move |_| filter_kind.set("docs".into()),
                        "{lbl_docs}"
                    }
                    button {
                        r#type: "button",
                        class: if kind == "3d" { "setup-step-btn active" } else { "setup-step-btn" },
                        onclick: move |_| filter_kind.set("3d".into()),
                        "{lbl_models}"
                    }
                    button {
                        r#type: "button",
                        class: if kind == "private" { "setup-step-btn active" } else { "setup-step-btn" },
                        onclick: move |_| filter_kind.set("private".into()),
                        "{lbl_private}"
                    }
                }
                if !topic_chips.is_empty() {
                    h5 { style: "margin: 1em 0 0.4em; color:#9eb4c2;", "Topics" }
                    div {
                        class: "chip-list",
                        for topic in topic_chips {
                            {
                                let t_val = topic.clone();
                                rsx! {
                                    button {
                                        key: "{topic}",
                                        r#type: "button",
                                        class: "chip",
                                        onclick: move |_| query.set(t_val.clone()),
                                        "# {topic}"
                                    }
                                }
                            }
                        }
                    }
                }
            }
            section {
                class: "lib-pane",
                div {
                    class: "browser-bar-row",
                    input {
                        class: "input-field",
                        placeholder: "Search titles, words, people, or topics…",
                        value: "{query}",
                        oninput: move |e| query.set(e.value()),
                    }
                    button {
                        r#type: "button",
                        class: "sanctum-issue",
                        onclick: move |_| add_open.set(!add_open()),
                        "{lbl_add}"
                    }
                }
                if add_open() {
                    div {
                        class: "setup-panel",
                        style: "margin-bottom: 0.9em;",
                        input {
                            class: "input-field",
                            placeholder: "Title (e.g. Catchment Observation Note)",
                            value: "{new_title}",
                            oninput: move |e| new_title.set(e.value()),
                        }
                        textarea {
                            class: "input-field",
                            rows: "3",
                            placeholder: "Paste text or notes — Webizen indexes names, dates, and topics locally…",
                            value: "{new_body}",
                            oninput: move |e| new_body.set(e.value()),
                        }
                        div {
                            class: "setup-actions",
                            button {
                                r#type: "button",
                                class: "sanctum-issue",
                                onclick: move |_| {
                                    let t = new_title().trim().to_string();
                                    let b = new_body().trim().to_string();
                                    if t.is_empty() && b.is_empty() {
                                        return;
                                    }
                                    let uri = format!(
                                        "urn:webizen:library:item-{}",
                                        state.read().semantic_fs.entries.len() + 1
                                    );
                                    let created = state.write().semantic_fs.ingest_semantic_asset(
                                        &uri,
                                        &t,
                                        "text/plain",
                                        &b,
                                        &[],
                                        None,
                                        None,
                                        "private",
                                    );
                                    selected_uri.set(created.asset_uri);
                                    new_title.set(String::new());
                                    new_body.set(String::new());
                                    add_open.set(false);
                                },
                                "Save & Index Locally"
                            }
                            button {
                                r#type: "button",
                                class: "ribbon-btn",
                                onclick: move |_| add_open.set(false),
                                "Cancel"
                            }
                        }
                    }
                }
                div {
                    class: "lib-cards",
                    for entry in filtered {
                        {
                            let uri = entry.asset_uri.clone();
                            let is_sel = active_entry
                                .as_ref()
                                .is_some_and(|a| a.asset_uri == entry.asset_uri);
                            rsx! {
                                button {
                                    key: "{entry.asset_uri}",
                                    r#type: "button",
                                    class: if is_sel { "lib-card selected" } else { "lib-card" },
                                    onclick: move |_| selected_uri.set(uri.clone()),
                                    h4 { "{entry.title}" }
                                    small { "{entry.excerpt}" }
                                }
                            }
                        }
                    }
                }
            }
            aside {
                class: "lib-pane",
                if let Some(sel) = active_entry {
                    h3 { style: "margin-top:0;", "{sel.title}" }
                    if is_3d_selected {
                        Holo10dViewport {
                            state,
                            specimen_id: sel.asset_uri.clone(),
                            specimen_label: sel.title.clone(),
                        }
                    }
                    p { style: "color:#9eb4c2; font-size:0.9em;", "{sel.excerpt}" }
                    h5 { style: "margin: 0.8em 0 0.3em;", "{lbl_found}" }
                    div {
                        class: "chip-list",
                        for entity in sel.depicts.iter().take(8) {
                            span { key: "{entity}", class: "chip", "{entity}" }
                        }
                        for topic in sel.topics.iter().take(8) {
                            span { key: "{topic}", class: "chip", "# {topic}" }
                        }
                    }
                    if let Some(ana) = sel.analytics.first() {
                        small { style: "color:#9eb4c2; display:block; margin-bottom:0.8em;", "{ana.summary}" }
                    }
                    div {
                        class: "setup-actions",
                        button {
                            r#type: "button",
                            class: "sanctum-issue",
                            onclick: move |_| {
                                crate::guest_ipc::enqueue_command(
                                    crate::guest_ipc::GuestIpcCommand::OpenApp(GuestAppKind::Poet),
                                );
                            },
                            "Open in Poet"
                        }
                        button {
                            r#type: "button",
                            class: "ribbon-btn",
                            onclick: move |_| {
                                crate::guest_ipc::enqueue_command(
                                    crate::guest_ipc::GuestIpcCommand::OpenApp(GuestAppKind::Browser),
                                );
                            },
                            "Open in Browser"
                        }
                    }
                } else {
                    p { "No matching items yet. Click Add Item to save a document or note." }
                }
            }
        }
    }
}

#[component]
fn StandaloneBrowserView(mut state: Signal<ShellState>, prefs: Signal<GuestPreferences>) -> Element {
    let mut tabs = use_signal(|| {
        vec![
            ("Start Page".to_string(), "https://dev.civics.au".to_string()),
        ]
    });
    let mut active_tab = use_signal(|| 0usize);
    let mut address = use_signal(|| "https://dev.civics.au".to_string());
    let mut saved_notice = use_signal(String::new);

    let lex = UiLexicon::embedded();
    let lang = prefs.read().locale.clone();
    let lbl_new_tab = lex.label("urn:webizen:ui:browser/newTab", &lang).to_string();
    let lbl_save = lex
        .label("urn:webizen:ui:browser/saveToLibrary", &lang)
        .to_string();

    let tab_list = tabs();
    let idx = active_tab().min(tab_list.len().saturating_sub(1));

    rsx! {
        div {
            div {
                class: "browser-tab-strip",
                for (i, (title, url)) in tab_list.iter().enumerate() {
                    {
                        let tab_url = url.clone();
                        rsx! {
                            button {
                                key: "{i}",
                                r#type: "button",
                                class: if i == idx { "sanctum-issue" } else { "ribbon-btn" },
                                onclick: move |_| {
                                    active_tab.set(i);
                                    address.set(tab_url.clone());
                                },
                                "{title}"
                            }
                        }
                    }
                }
                button {
                    r#type: "button",
                    class: "ribbon-btn",
                    onclick: move |_| {
                        let next_idx = tabs().len();
                        tabs.write().push((format!("Tab {}", next_idx + 1), "https://".to_string()));
                        active_tab.set(next_idx);
                        address.set("https://".to_string());
                    },
                    "{lbl_new_tab}"
                }
            }
            div {
                class: "browser-bar-row",
                input {
                    class: "input-field",
                    value: "{address}",
                    oninput: move |e| {
                        let val = e.value();
                        address.set(val.clone());
                        if let Some(tab) = tabs.write().get_mut(idx) {
                            tab.1 = val;
                        }
                    },
                }
                button {
                    r#type: "button",
                    class: "sanctum-issue",
                    onclick: move |_| {
                        let url = address().trim().to_string();
                        if url.is_empty() {
                            return;
                        }
                        let title = format!("Saved Page · {url}");
                        state.write().semantic_fs.ingest_semantic_asset(
                            &url,
                            &title,
                            "text/html",
                            &format!("Saved from Webizen Browser: {url}"),
                            &[],
                            None,
                            None,
                            "private",
                        );
                        saved_notice.set(format!("Saved {url} to your Hypermedia Library."));
                    },
                    "{lbl_save}"
                }
            }
            if !saved_notice().is_empty() {
                p { style: "color:#5be09d; font-size:0.9em;", "{saved_notice()}" }
            }
            div {
                class: "browser-surface",
                h3 { style: "margin-top:0;", "{address()}" }
                p {
                    style: "color:#9eb4c2;",
                    "Clean standalone Webizen Browser window. Use Save to Library to keep any page locally and index it with QualiaDB NLP."
                }
            }
        }
    }
}

#[component]
fn StandaloneSanctuaryView(state: Signal<ShellState>, prefs: Signal<GuestPreferences>) -> Element {
    let mut unlock_input = use_signal(String::new);
    let mut unlock_status = use_signal(String::new);
    let p = prefs.read().clone();
    let private_items: Vec<SemanticAssetEntry> = state
        .read()
        .semantic_fs
        .entries
        .iter()
        .filter(|e| e.section == "private" || e.section == "secret")
        .cloned()
        .collect();

    rsx! {
        div {
            class: "setup-panel",
            h2 { style: "margin-top:0;", "Sanctuary" }
            div {
                class: "setup-card",
                div {
                    h4 { "Unlock Passcode" }
                    p {
                        if p.has_passcode() {
                            "Protected by your local passcode."
                        } else {
                            "No passcode set yet — open Webizen Setup to create one."
                        }
                    }
                }
                if p.has_passcode() {
                    div {
                        class: "setup-actions",
                        input {
                            class: "input-field",
                            r#type: "password",
                            placeholder: "Verify passcode…",
                            value: "{unlock_input}",
                            oninput: move |e| unlock_input.set(e.value()),
                        }
                        button {
                            r#type: "button",
                            class: "sanctum-issue",
                            onclick: move |_| {
                                let ok = prefs.read().verify_passcode(&unlock_input());
                                unlock_status.set(if ok {
                                    "Passcode verified.".into()
                                } else {
                                    "Passcode did not match.".into()
                                });
                            },
                            "Verify"
                        }
                    }
                } else {
                    button {
                        r#type: "button",
                        class: "sanctum-issue",
                        onclick: move |_| {
                            crate::guest_ipc::enqueue_command(
                                crate::guest_ipc::GuestIpcCommand::OpenApp(GuestAppKind::Setup),
                            );
                        },
                        "Open Setup"
                    }
                }
            }
            if !unlock_status().is_empty() {
                p { "{unlock_status()}" }
            }
            div {
                class: "setup-card",
                div {
                    h4 { "Recovery Words Backup" }
                    p {
                        if p.recovery_phrase_acknowledged {
                            "You confirmed your 12 recovery words are stored safely offline."
                        } else {
                            "Not confirmed yet — open Webizen Setup to record your 12 recovery words."
                        }
                    }
                }
            }
            h3 { "Private Records ({private_items.len()})" }
            div {
                class: "lib-cards",
                for item in private_items {
                    div {
                        key: "{item.asset_uri}",
                        class: "lib-card",
                        h4 { "{item.title}" }
                        small { "{item.excerpt}" }
                    }
                }
            }
        }
    }
}
