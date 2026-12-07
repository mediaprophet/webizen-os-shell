// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND-4.0

use crate::state::{session, ShellState, VolumeStage};
use aether::prelude::*;
use std::path::Path;
use webizen_ua_os::{
    discover_synth_service_status, evaluate_and_seal_directory_gated_asset,
    poet_analyze_and_seal_gazetteer, resolve_webizen_au_native_surface, AssetLicensingRegime,
    BrowserExecutionMode, DirectoryReadyInput, MyAgentsAttributionRequest,
};

const MODALITY_LABS: [&str; 8] = [
    "ShEx -> N3Logic -> SHACL (Non-Thing RDFS)",
    "Deontic SDL+ & Hohfeldian Jural Correlatives",
    "Paraconsistent 0x30 Contradiction Comparison",
    "Dung Abstract Argumentation & Evidence",
    "Pearl do(...) Causal Interventions",
    "LTL / Allen Interval Temporal Traces",
    "Cellular Sheaf Cohomology (GTOPSHEF)",
    "QUDT Dimensional & Unit-Firewall Verification",
];

#[component]
pub fn DirectoryGatedSynth400AndGalaxyBanner(mut state: Signal<ShellState>) -> Element {
    let mut synth_status = use_signal(|| discover_synth_service_status(None));
    let mut galaxy_open = use_signal(|| false);
    let mut scratch_mode = use_signal(|| false);
    let mut regime_b = use_signal(|| false);
    let mut dir_scope = use_signal(String::new);
    let mut dir_relation = use_signal(String::new);
    let mut virtual_entity = use_signal(|| String::from("VirtualEntity:HomelessnessServicePattern"));
    let mut virtual_property = use_signal(|| String::from("VirtualProperty:hohfeldUnmetDutyCorrelative"));
    let mut modality_idx = use_signal(|| 0usize);
    let mut unrecorded_term = use_signal(|| String::from("Ngurra-Care-Locus · رعاية"));
    let mut term_modality = use_signal(|| String::from("Text+PhoneticSchema+CeremonialVisual"));
    let mut term_definition = use_signal(|| {
        String::from("Intensional lived-place care relation guarded by TK/BC custodianship; zero lossy English collapse.")
    });
    let mut galaxy_receipt = use_signal(String::new);

    let synth = synth_status.read().clone();
    let (fabric_did, contact_count, storage_path) = {
        let s = state.read();
        let storage = session()
            .map(|sess| sess.host.storage.clone())
            .unwrap_or_else(|| Path::new(".").to_path_buf());
        (s.fabric_did.clone(), s.directory_contacts.len(), storage)
    };
    let derived_relation = if !dir_relation.read().trim().is_empty() {
        dir_relation.read().clone()
    } else if contact_count > 0 {
        format!("spc:SocialRelation(contacts={contact_count})")
    } else {
        String::new()
    };
    let gate_receipt = evaluate_and_seal_directory_gated_asset(
        &storage_path,
        &DirectoryReadyInput {
            principal_did: fabric_did,
            directory_scope_id: dir_scope.read().clone(),
            relation_ref: derived_relation,
            is_ephemeral_scratch: scratch_mode(),
        },
        &MyAgentsAttributionRequest {
            asset_slug: "poet-synth-workbench-asset".into(),
            artifact_kind: "hmc".into(),
            agent_instrument_ref: "agent:software:local-instrument".into(),
            employed_construct_cost_minor_units: 120,
            exploratory_construct_cost_minor_units: 45,
            licensing_regime: if regime_b() {
                AssetLicensingRegime::OngoingCommercialRoyaltyProfile
            } else {
                AssetLicensingRegime::SelfExtinguishingCommonsProfile
            },
            qdnf_daemon_port: 4242,
        },
    );

    let drawer_open = galaxy_open();
    let active_modality = MODALITY_LABS[modality_idx() % MODALITY_LABS.len()];
    let ve_val = virtual_entity.read().clone();
    let vp_val = virtual_property.read().clone();
    let term_val = unrecorded_term.read().clone();
    let mod_val = term_modality.read().clone();
    let def_val = term_definition.read().clone();
    let scope_val = dir_scope.read().clone();
    let rel_val = dir_relation.read().clone();
    let rec_msg = galaxy_receipt.read().clone();

    rsx! {
        section {
            class: "plane-card",
            aria_label: "1,186-Morphism Synth, Directory Gate and Thoughtware Galaxy",
            header {
                h4 { "Synth {synth.in_process_morphisms}-Morphism Workbench · Turn 1D Directory Gate · Thoughtware Galaxy" }
                p { class: "muted", "{synth.mode_summary} · {synth.license_notice}" }
            }
            div {
                class: "orb-sectors",
                button {
                    r#type: "button",
                    class: "ribbon-btn",
                    onclick: move |_| synth_status.set(discover_synth_service_status(None)),
                    if synth.standalone_running {
                        "Standalone Synth :{synth.port} Active"
                    } else {
                        "Probe Standalone Synth :8787+"
                    }
                }
                button {
                    r#type: "button",
                    class: if scratch_mode() { "ribbon-btn active" } else { "ribbon-btn" },
                    onclick: move |_| {
                        let next = !scratch_mode();
                        scratch_mode.set(next);
                    },
                    if scratch_mode() { "Mode: Ephemeral Scratch" } else { "Mode: Directory-Sealed Asset" }
                }
                button {
                    r#type: "button",
                    class: if regime_b() { "ribbon-btn active" } else { "ribbon-btn" },
                    onclick: move |_| {
                        let next = !regime_b();
                        regime_b.set(next);
                    },
                    if regime_b() { "Regime B · Ongoing Commercial" } else { "Regime A · Self-Extinguishing" }
                }
                button {
                    r#type: "button",
                    class: if drawer_open { "sanctum-issue active" } else { "sanctum-issue" },
                    onclick: move |_| galaxy_open.set(!drawer_open),
                    if drawer_open { "Close Thoughtware Galaxy Studio" } else { "Open Thoughtware Galaxy Studio" }
                }
                button {
                    r#type: "button",
                    class: "sanctum-issue",
                    onclick: move |_| {
                        let mut s = state.write();
                        s.browser_url = "https://webizen.au".into();
                        s.browser_mode = BrowserExecutionMode::QualiaNative;
                        s.current_stage = VolumeStage::Browser;
                    },
                    "Launch webizen.au Native"
                }
            }
            if !gate_receipt.allowed {
                div {
                    class: "id-list",
                    role: "alert",
                    p { strong { "Turn 1D Directory-First Gate: " } "{gate_receipt.summary}" }
                    button {
                        r#type: "button",
                        class: "sanctum-issue",
                        onclick: move |_| state.write().current_stage = VolumeStage::Directory,
                        "Open Directory Setup"
                    }
                }
            } else {
                p { class: "muted", role: "status", "{gate_receipt.summary}" }
                p {
                    class: "path",
                    "My Agents: {gate_receipt.agent_instrument_ref} ({gate_receipt.acts_for_predicate}, vendor_authorship={gate_receipt.vendor_authorship_claimed}) · .qar employed={gate_receipt.employed_construct_cost_minor_units} + exploratory={gate_receipt.exploratory_construct_cost_minor_units} · Meters @ {gate_receipt.qdnf_meter_endpoint}"
                }
            }
            div {
                class: "input-row",
                input {
                    class: "input-field",
                    value: "{scope_val}",
                    placeholder: "Directory scope ID (e.g. dir:scope:housing-inquiry)…",
                    oninput: move |evt| dir_scope.set(evt.value()),
                }
                input {
                    class: "input-field",
                    value: "{rel_val}",
                    placeholder: "Relational connection ref (e.g. spc:coAuthorCircle)…",
                    oninput: move |evt| dir_relation.set(evt.value()),
                }
            }
            if drawer_open {
                details {
                    class: "tech-details-drawer",
                    open: true,
                    summary { "Thoughtware Galaxy Ontology Studio · 10D HOLO/Q42EMF64 · VirtualEntity/VirtualProperty · Q42LEX v4 UTF" }
                    p { class: "muted", "Manifold [q,v,w,x,y,z,t,α,μ,σ] · Active 40-Modality Lens: {active_modality}" }
                    div {
                        class: "orb-sectors",
                        for (idx, label) in MODALITY_LABS.iter().enumerate() {
                            button {
                                key: "{label}",
                                r#type: "button",
                                class: if modality_idx() == idx { "ribbon-btn active" } else { "ribbon-btn" },
                                onclick: move |_| modality_idx.set(idx),
                                "{label}"
                            }
                        }
                    }
                    div {
                        class: "input-row",
                        input {
                            class: "input-field",
                            value: "{ve_val}",
                            aria_label: "VirtualEntity identifier",
                            oninput: move |evt| virtual_entity.set(evt.value()),
                        }
                        input {
                            class: "input-field",
                            value: "{vp_val}",
                            aria_label: "VirtualProperty relation",
                            oninput: move |evt| virtual_property.set(evt.value()),
                        }
                    }
                    div {
                        class: "input-row",
                        input {
                            class: "input-field",
                            dir: "auto",
                            value: "{term_val}",
                            aria_label: "Unrecorded UTF/BiDi term",
                            placeholder: "Unrecorded multilingual / BiDi term (Q42LEX v4)…",
                            oninput: move |evt| unrecorded_term.set(evt.value()),
                        }
                        input {
                            class: "input-field",
                            value: "{mod_val}",
                            aria_label: "SemanticModality",
                            oninput: move |evt| term_modality.set(evt.value()),
                        }
                    }
                    input {
                        class: "input-field",
                        dir: "auto",
                        value: "{def_val}",
                        aria_label: "Intensional N3/SHACL definition",
                        oninput: move |evt| term_definition.set(evt.value()),
                    }
                    div {
                        class: "orb-sectors",
                        button {
                            r#type: "button",
                            class: "sanctum-issue",
                            onclick: move |_| {
                                let snippet = format!(
                                    "[Q42LEX v4 · {active_modality}] {ve_val} --({vp_val})--> \"{term_val}\" [{mod_val}]: {def_val}"
                                );
                                let gaz = poet_analyze_and_seal_gazetteer(&snippet);
                                let mut s = state.write();
                                s.poet_doc_input = snippet.clone();
                                s.poet_gazetteer = Some(gaz);
                                galaxy_receipt.set(format!("Activated in Gazetteer & Thoughtware Galaxy: {snippet}"));
                            },
                            "Mint Q42LEX v4 UTF Term & Activate Gazetteer"
                        }
                        button {
                            r#type: "button",
                            class: "ribbon-btn",
                            onclick: move |_| {
                                let mut s = state.write();
                                s.browser_url = "https://galaxy.webizen.au".into();
                                s.browser_mode = BrowserExecutionMode::QualiaNative;
                                s.current_stage = VolumeStage::Browser;
                            },
                            "Open galaxy.webizen.au (10D HOLO)"
                        }
                    }
                    if !rec_msg.is_empty() {
                        p { class: "path", role: "status", dir: "auto", "{rec_msg}" }
                    }
                }
            }
        }
    }
}

#[component]
pub fn NativeWebizenAuAnvilBanner(mut state: Signal<ShellState>) -> Element {
    let (url, daemon_label, active_mode) = {
        let s = state.read();
        (s.browser_url.clone(), s.daemon_label.clone(), s.browser_mode)
    };
    let local_runtime_present = session().is_some()
        && !daemon_label.to_ascii_lowercase().contains("offline");

    let surface_desc = session().map(|sess| {
        resolve_webizen_au_native_surface(&url, &sess.gpu, local_runtime_present, sess.host.port)
    });
    let meters_joined = surface_desc
        .as_ref()
        .map(|d| d.five_meters.join(" · "))
        .unwrap_or_default();

    rsx! {
        section {
            class: "plane-card",
            aria_label: "Native webizen.au Anvil GPU Surface",
            if let Some(desc) = surface_desc {
                p {
                    strong { "Anvil Native GPU Surface: " }
                    "{desc.renderer_backend} (wg={desc.anvil_workgroup_size}) · "
                    if desc.wasm_fallback_active {
                        "WASM Fallback Active (no local :4242 runtime)"
                    } else {
                        "WASM Bypassed"
                    }
                    " · Mode={active_mode.code()}"
                }
                p {
                    class: "path",
                    "{desc.summary} · Meters: {meters_joined}"
                }
            } else {
                p { class: "muted", "Session initialising — Anvil/Etalon GPU probe pending." }
            }
            div {
                class: "orb-sectors",
                for (label, dest) in [
                    ("Launch https://webizen.au (QualiaNative)", "https://webizen.au"),
                    ("Open galaxy.webizen.au (10D Studio)", "https://galaxy.webizen.au"),
                    ("Open poet.webizen.au (Native Poet)", "https://poet.webizen.au"),
                ] {
                    button {
                        key: "{dest}",
                        r#type: "button",
                        class: "sanctum-issue",
                        onclick: move |_| {
                            let mut s = state.write();
                            s.browser_url = dest.to_string();
                            s.browser_mode = BrowserExecutionMode::QualiaNative;
                        },
                        "{label}"
                    }
                }
            }
        }
    }
}
