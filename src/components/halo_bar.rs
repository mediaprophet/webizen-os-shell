// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND-4.0

use super::dev_inspector::toggle_dev_inspector;
use super::holo_glyph::{eval_vibe_icon_omega, HoloGlyphIcon, HoloGlyphKind};
use super::vibe_etalon_renderer::{
    ChromeStripOrientation, VibeChromeBarDelegate, VibeChromeGpuSnapshot,
};
use super::vibe_etalon_surface::theme_for_preset;
use crate::state::{ShellState, VolumeStage};
use aether::prelude::*;
use aether_native::{CustomWidgetAttr, EtalonVectorWidget};
use std::sync::{Arc, Mutex};
use webizen_ua_os::{compile_vibe_chrome_to_etalon, CareAlertSeverity, DEFAULT_SHELL_CHROME_VIBE};

const VIBE_HALO_RAIL_GPU_ID: usize = 0x5652_4149;

const HUMAN: &[(&str, VolumeStage, HoloGlyphKind)] = &[
    ("Talk", VolumeStage::Talk, HoloGlyphKind::TalkWave),
    ("Mail", VolumeStage::Mail, HoloGlyphKind::MailToroid),
    (
        "Directory",
        VolumeStage::Directory,
        HoloGlyphKind::DirectoryConstellation,
    ),
];

const VOLUMES: &[(&str, VolumeStage, HoloGlyphKind)] = &[
    ("Browser", VolumeStage::Browser, HoloGlyphKind::BrowserGlobe10d),
    ("Sanctuary", VolumeStage::Keep, HoloGlyphKind::KeepVaultShield),
    ("Library", VolumeStage::Library, HoloGlyphKind::LibraryTesseract),
    (
        "Instruments",
        VolumeStage::Instruments,
        HoloGlyphKind::InstrumentsOscillator,
    ),
    ("Poet+Synth", VolumeStage::Poet, HoloGlyphKind::PoetQuillMobius),
    (
        "WellFair",
        VolumeStage::Wellfair,
        HoloGlyphKind::WellfairHeartDyad,
    ),
    (
        "Wallet",
        VolumeStage::Wallet,
        HoloGlyphKind::WalletLightningLoop,
    ),
    (
        "Settings",
        VolumeStage::Settings,
        HoloGlyphKind::SettingsGearHarmonic,
    ),
    ("Admin", VolumeStage::Admin, HoloGlyphKind::AdminSentinelCube),
];

#[component]
pub fn HaloBar(mut state: Signal<ShellState>) -> Element {
    let chrome = use_hook(|| {
        compile_vibe_chrome_to_etalon(DEFAULT_SHELL_CHROME_VIBE)
            .expect("bundled shell-chrome.vibe always compiles")
    });
    let (gpu_snap, gpu_attr) = use_hook(|| {
        let snap = Arc::new(Mutex::new(VibeChromeGpuSnapshot {
            orientation: ChromeStripOrientation::LeftRail,
            ..VibeChromeGpuSnapshot::default()
        }));
        let widget = EtalonVectorWidget::new(VibeChromeBarDelegate::new(Arc::clone(&snap)));
        let attr = CustomWidgetAttr::with_stable_id(VIBE_HALO_RAIL_GPU_ID, widget);
        (snap, attr)
    });

    let s = state.read();
    let preset = s.theme_preset;
    let corner_px = f32::from(s.personalisation.active.corner_style.radius_px());
    let current = s.current_stage;
    let peers = s.p2p_peers_count;
    let nym = s.nym_mixnet_active;
    let os_user = s.os_username.clone();
    let spatial = s.spatial_mode;
    let launcher_open = s.launcher_open;
    let inspect_open = s.dev_inspector_open;
    let dev_help_open = s.dev_help_tooltips_open;
    let control_center_open = s.control_center_drawer_open;
    let animating = s.animate_icons && !s.reduced_motion;
    let omega = eval_vibe_icon_omega(&s.icon_vibe_formula);
    let high_contrast = s.theme_preset == "theme-obsidian";
    let pending_notices = s.os_control_center.notification_count();
    let active_jobs = s.os_control_center.active_job_count();
    let control_center_label =
        format!("OS notifications and jobs: {pending_notices} unread, {active_jobs} active jobs");
    let active_care_alerts = s
        .host_stewardship
        .care_alerts
        .iter()
        .filter(|alert| !alert.resolved_or_reversed && alert.severity >= CareAlertSeverity::Urgent)
        .count();
    let care_alert_label = if active_care_alerts == 1 {
        "1 urgent care alert".to_owned()
    } else {
        format!("{active_care_alerts} urgent care alerts")
    };
    drop(s);
    if let Ok(mut guard) = gpu_snap.lock() {
        guard.theme = theme_for_preset(preset, corner_px);
    }
    let brand_label = chrome.brand.to_uppercase();

    rsx! {
        nav {
            class: "halo",
            aria_label: "Humans-first spatial halo",
            style: "position:relative;background:transparent;",
            object {
                aria_hidden: "true",
                style: "position:absolute;left:0;top:0;width:100%;height:100%;display:block;pointer-events:none;z-index:0;",
                data: gpu_attr.clone(),
            }
            span { class: "brand-slot", style: "position:relative;z-index:1;", "{brand_label}" }
            if spatial {
                span { class: "brand-slot", "spatial · etalon" }
            }
            button {
                r#type: "button",
                class: "fav omni-intent-launch",
                title: "Open the semantic command palette (Ctrl+K)",
                aria_keyshortcuts: "Control+K",
                aria_expanded: if launcher_open { "true" } else { "false" },
                onclick: move |_| state.write().launcher_open = true,
                span {
                    class: "orb",
                    aria_hidden: "true",
                    HoloGlyphIcon {
                        kind: HoloGlyphKind::CommandOrb,
                        active: launcher_open,
                        animating,
                        omega,
                        high_contrast,
                    }
                }
                span { class: "label", "Commands" }
            }
            button {
                r#type: "button",
                class: "fav inspect-launch",
                id: "open-inspect",
                title: "Inspect technical details (F12)",
                aria_keyshortcuts: "F12",
                aria_expanded: if inspect_open { "true" } else { "false" },
                aria_controls: "dev-inspector-drawer",
                onclick: move |_| toggle_dev_inspector(&mut state.write()),
                span {
                    class: "orb",
                    aria_hidden: "true",
                    HoloGlyphIcon {
                        kind: HoloGlyphKind::CommandOrb,
                        active: inspect_open,
                        animating,
                        omega,
                        high_contrast,
                    }
                }
                span { class: "label", "Inspect" }
            }
            button {
                r#type: "button",
                class: if dev_help_open { "fav active" } else { "fav" },
                id: "toggle-dev-help",
                title: "Toggle floating Dev/Help explanation container (off by default for a clean workspace)",
                aria_pressed: if dev_help_open { "true" } else { "false" },
                onclick: move |_| {
                    let mut shell = state.write();
                    shell.dev_help_tooltips_open = !shell.dev_help_tooltips_open;
                },
                span { class: "label", if dev_help_open { "💡 Help: On" } else { "💡 Help" } }
            }
            button {
                r#type: "button",
                class: "fav",
                id: "cycle-theme-look",
                title: "Cycle studio look (Atelier Daylight, Cinema D65, Botanical, Observatory Brass, Spatial…)",
                onclick: move |_| {
                    state.write().cycle_look_theme();
                },
                span { class: "label", "🎨 Look" }
            }
            button {
                r#type: "button",
                class: "fav",
                id: "open-font-library",
                title: "Open Font Library & Language Scripts (All world languages + vendor/OS fonts)",
                onclick: move |_| {
                    let mut s = state.write();
                    s.font_library.ensure_system_fonts_scanned();
                    s.font_library.drawer_open = !s.font_library.drawer_open;
                },
                span { class: "label", "🔤 Fonts" }
            }
            button {
                r#type: "button",
                class: "fav",
                id: "open-personalisation-studio",
                title: "Make It Yours · Personalisation Studio (identity, colors, atmosphere, layout & profiles)",
                onclick: move |_| {
                    let mut s = state.write();
                    s.personalisation.drawer_open = !s.personalisation.drawer_open;
                },
                span { class: "label", "✨ Yours" }
            }
            button {
                r#type: "button",
                class: "fav",
                id: "toggle-local-voice",
                title: "100% Local Offline Voice Assistant (.p64 · 0 bytes egress)",
                onclick: move |_| {
                    let mut s = state.write();
                    s.local_voice.bound_language_bcp47 = s.font_library.primary_language.clone();
                    s.local_voice.toggle_listening();
                },
                span { class: "label", "🎙 Voice" }
            }
            button {
                r#type: "button",
                class: "fav os-control-center-launch",
                title: "{control_center_label}",
                aria_label: "{control_center_label}",
                aria_expanded: if control_center_open { "true" } else { "false" },
                aria_controls: "os-control-center-drawer",
                onclick: move |_| {
                    let mut shell = state.write();
                    shell.control_center_drawer_open = !shell.control_center_drawer_open;
                },
                span {
                    class: "orb",
                    aria_hidden: "true",
                    HoloGlyphIcon {
                        kind: HoloGlyphKind::NotificationsBell,
                        active: control_center_open || pending_notices > 0,
                        animating,
                        omega,
                        high_contrast,
                    }
                }
                span { class: "label", "OS Notifications & Jobs" }
                span { class: "label", "{pending_notices} unread · {active_jobs} jobs" }
            }
            h2 { "Humans" }
            for (name, stage_item, glyph_kind) in HUMAN.iter() {
                {
                    let stage = *stage_item;
                    let kind = *glyph_kind;
                    let pressed = current == stage;
                    rsx! {
                        button {
                            key: "{name}",
                            r#type: "button",
                            class: "fav human",
                            aria_pressed: if pressed { "true" } else { "false" },
                            onmouseenter: move |_| {
                                if state.peek().dev_help_tooltips_open {
                                    state.write().hovered_concept_iri =
                                        Some(crate::state::concept_iri_for_stage(stage).to_string());
                                }
                            },
                            onclick: move |_| {
                                let mut s = state.write();
                                if s.current_stage == stage {
                                    s.current_stage = VolumeStage::None;
                                } else {
                                    s.current_stage = stage;
                                    s.active_plane = stage.primary_plane();
                                }
                                s.orb_open = false;
                            },
                            span {
                                class: "orb",
                                aria_hidden: "true",
                                HoloGlyphIcon {
                                    kind,
                                    active: pressed,
                                    animating,
                                    omega,
                                    high_contrast,
                                }
                            }
                            span { class: "label", "{name}" }
                        }
                    }
                }
            }
            div { class: "sep", role: "separator", aria_hidden: "true" }
            h2 { "Volumes" }
            for (name, stage_item, glyph_kind) in VOLUMES.iter() {
                {
                    let stage = *stage_item;
                    let kind = *glyph_kind;
                    let pressed = current == stage;
                    rsx! {
                        button {
                            key: "{name}",
                            r#type: "button",
                            class: "fav",
                            aria_pressed: if pressed { "true" } else { "false" },
                            onmouseenter: move |_| {
                                if state.peek().dev_help_tooltips_open {
                                    state.write().hovered_concept_iri =
                                        Some(crate::state::concept_iri_for_stage(stage).to_string());
                                }
                            },
                            onclick: move |_| {
                                let mut s = state.write();
                                if s.current_stage == stage {
                                    s.current_stage = VolumeStage::None;
                                } else {
                                    s.current_stage = stage;
                                    s.active_plane = stage.primary_plane();
                                }
                                s.orb_open = false;
                            },
                            span {
                                class: "orb",
                                aria_hidden: "true",
                                HoloGlyphIcon {
                                    kind,
                                    active: pressed,
                                    animating,
                                    omega,
                                    high_contrast,
                                }
                            }
                            span { class: "label", "{name}" }
                            if stage == VolumeStage::Wellfair && active_care_alerts > 0 {
                                span {
                                    class: "urgent-care-pill",
                                    aria_label: "{care_alert_label}",
                                    title: "{care_alert_label}",
                                    "{active_care_alerts}"
                                }
                            }
                        }
                    }
                }
            }
            div { class: "sep", role: "separator", aria_hidden: "true" }
            span { class: "brand-slot", "os:{os_user}" }
            span { class: "brand-slot", "{peers} peers" }
            span { class: "brand-slot", if nym { "Nym live" } else { "Nym standby" } }
        }
    }
}
