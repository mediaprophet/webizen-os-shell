// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND 4.0

use std::collections::BTreeMap;
use std::path::PathBuf;

use aether::prelude::*;
use webizen_ua_os::directory_commons_host::{
    load_or_init_sanctuary_directory, save_sanctuary_directory, slugify, ApparatusKind,
    ConnectionCeremonyKind, ControlStage, CurationStatus, DirectoryAssetReadinessGate,
    DirectorySubjectKind, EnumeratedIdentity, GuardianshipBinding, GuardianshipRegimeKind,
    MountedSemanticInstrument, PairwiseConnectionRecord, PersonalOntologyConcept,
    StoreAndForwardRelay, UserOrganisedDirectoryStore, UserOrganisedEntry,
    DirectoryWorkScopeKind,
};
use webizen_ua_os::validate_human_centric_host_nomenclature;

use crate::state::{session, ShellState};

fn resolve_storage(state: &Signal<ShellState>) -> Option<PathBuf> {
    session().map(|s| s.host.storage.clone()).or_else(|| {
        let raw = state.read().storage_display.clone();
        (!raw.trim().is_empty()).then(|| PathBuf::from(raw))
    })
}

fn persist_store(state: &Signal<ShellState>, store: &UserOrganisedDirectoryStore, notice: &mut Signal<String>, ok_msg: &str) {
    if let Some(root) = resolve_storage(state) {
        match save_sanctuary_directory(&root, store) {
            Ok(()) => notice.set(format!("{ok_msg} (saved to sanctuary_directory.q42)")),
            Err(err) => notice.set(format!("Save error: {err}")),
        }
    } else {
        notice.set(format!("{ok_msg} (in-memory; no DeviceSession storage root)"));
    }
}

fn parse_subject_kind(kind: &str, principal_did: &str, entity_ctx: &str) -> DirectorySubjectKind {
    match kind {
        "legal_org" => DirectorySubjectKind::LegalOrganization { controlling_mind_dids: vec![principal_did.into()] },
        "software_agent" => DirectorySubjectKind::SoftwareAgentInstrument {
            directing_principal_dids: vec![principal_did.into()],
            entity_contexts: entity_ctx.split(',').map(str::trim).filter(|s| !s.is_empty()).map(str::to_string).collect(),
        },
        "place_ecosystem" => DirectorySubjectKind::PlaceOrEcosystem {
            bioregion_or_country: (!entity_ctx.trim().is_empty()).then(|| entity_ctx.trim().to_string()),
        },
        "device_apparatus" => DirectorySubjectKind::PairedDeviceOrApparatus { apparatus_kind: ApparatusKind::WebizenHostAppliance },
        "project_topic" => DirectorySubjectKind::ProjectOrCivicsTopic {
            scope_kind: DirectoryWorkScopeKind::TopicOrServicePatternInquiry,
        },
        _ => DirectorySubjectKind::NaturalPerson,
    }
}

fn parse_guardianship_regime(raw: &str) -> GuardianshipRegimeKind {
    match raw {
        "ecological_cultural" => GuardianshipRegimeKind::EcologicalAndCulturalCustodianship,
        "collective_fiduciary" => GuardianshipRegimeKind::CollectiveFiduciaryStewardship,
        "instrumental_apparatus" => GuardianshipRegimeKind::InstrumentalApparatus,
        _ => GuardianshipRegimeKind::HumanSupportedAgency,
    }
}

#[component]
pub fn UserOrganisedDirectoryPanel(mut state: Signal<ShellState>) -> Element {
    let mut store = use_signal(|| match resolve_storage(&state) {
        Some(root) => load_or_init_sanctuary_directory(&root),
        None => UserOrganisedDirectoryStore::default(),
    });
    let mut notice = use_signal(String::new);
    let mut principal_did = use_signal(|| "did:qi:principal:local".to_string());
    let mut principal_name = use_signal(|| "Sanctuary Natural Person".to_string());
    let mut rename_draft = use_signal(String::new);
    let mut entry_did = use_signal(String::new);
    let mut entry_name = use_signal(String::new);
    let mut entry_kind = use_signal(|| "natural_person".to_string());
    let mut entry_ctx = use_signal(|| "coop:community-grounds".to_string());
    let mut ceremony_kind = use_signal(|| "stranger".to_string());
    let mut ceremony_ctx = use_signal(|| "SocialWebNet :4242 Local Ceremony".to_string());
    let mut guard_subject = use_signal(String::new);
    let mut guard_did = use_signal(|| "did:qi:principal:local".to_string());
    let mut guard_regime = use_signal(|| "human_supported".to_string());
    let mut guard_basis = use_signal(|| "Supported decision-making mandate".to_string());
    let mut inst_iri = use_signal(|| "si:civics-housing-commons".to_string());
    let mut inst_title = use_signal(|| "Civics Housing & Care Commons Pack".to_string());
    let mut concept_iri = use_signal(|| "urn:personal:safe-sanctuary".to_string());
    let mut concept_lang = use_signal(|| "en".to_string());
    let mut concept_label = use_signal(|| "Safe Sanctuary & Kin".to_string());
    let mut concept_facet = use_signal(|| "wellbeing".to_string());

    let snap = store.read().clone();
    let (gate_ok, gate_msg) = match DirectoryAssetReadinessGate::evaluate(&snap, None, false) {
        Ok(r) => (true, format!("{} (relations: {}, scopes: {})", r.message, r.active_relation_count, r.active_scope_count)),
        Err(e) => (false, e),
    };
    let active_cats = snap.active_categories();
    let status_text = notice.read().clone();

    rsx! {
        section {
            class: "id-list",
            h4 { "User-Organised .q42 Relational Directory (Zero Lock-In)" }
            article {
                class: "vault-status-card",
                h5 { if gate_ok { "Turn 1D Asset-Creation Gate: READY" } else { "Turn 1D Asset-Creation Gate: ONBOARDING REQUIRED" } }
                p { "{gate_msg}" }
                if let Some(p) = &snap.sanctuary_principal {
                    p { class: "muted", "Active Sanctuary Principal: {p.display_name} ({p.principal_did})" }
                }
                div {
                    class: "input-row",
                    input { class: "input-field", value: "{principal_did}", placeholder: "did:qi:principal:…", oninput: move |e| principal_did.set(e.value()) }
                    input { class: "input-field", value: "{principal_name}", placeholder: "Natural Person display name…", oninput: move |e| principal_name.set(e.value()) }
                    button {
                        r#type: "button", class: "sanctum-issue",
                        onclick: move |_| {
                            let (did, name) = (principal_did().trim().to_string(), principal_name().trim().to_string());
                            if validate_human_centric_host_nomenclature(&name).is_err() || did.is_empty() || name.is_empty() {
                                notice.set("Enter valid Human-Centric Principal DID and display name.".into());
                                return;
                            }
                            let mut s = store.write();
                            s.set_sanctuary_principal(did, name, true, true);
                            let _ = s.attest_personal_stewardship_scope(true);
                            persist_store(&state, &s, &mut notice, "Sanctuary Principal attested");
                        },
                        "Set Principal & Attest Scope"
                    }
                }
            }

            section {
                class: "plane-card",
                h5 { "Optional dir:Proposed Starter Suggestions ({active_cats.len()} active categories)" }
                div {
                    class: "input-row",
                    input { class: "input-field", value: "{rename_draft}", placeholder: "New UTF-8 label (e.g. Whānau / 社区)…", oninput: move |e| rename_draft.set(e.value()) }
                    button {
                        r#type: "button", class: "ribbon-btn",
                        onclick: move |_| { let mut s = store.write(); s.dismiss_all_starter_suggestions(); persist_store(&state, &s, &mut notice, "All starter suggestions dismissed"); },
                        "Dismiss All Suggestions"
                    }
                }
                div {
                    class: "plane-grid",
                    for sug in snap.starter_suggestions.iter() {
                        {
                            let (id, id_r, id_d, label) = (sug.id.clone(), sug.id.clone(), sug.id.clone(), sug.label.clone());
                            let st = match sug.curation_status {
                                CurationStatus::Proposed => "dir:Proposed",
                                CurationStatus::Attested => "dir:Attested",
                                CurationStatus::Dismissed => "dir:Dismissed",
                            };
                            rsx! {
                                div {
                                    key: "{id}", class: "plane-card",
                                    strong { "{label}" }
                                    p { class: "muted", "{id} · {st}" }
                                    div {
                                        class: "orb-sectors",
                                        button { r#type: "button", class: "ribbon-btn", onclick: move |_| { let mut s = store.write(); if s.attest_category(&id).is_ok() { persist_store(&state, &s, &mut notice, "Category attested"); } }, "Attest" }
                                        button {
                                            r#type: "button", class: "ribbon-btn",
                                            onclick: move |_| {
                                                let lbl = rename_draft().trim().to_string();
                                                if validate_human_centric_host_nomenclature(&lbl).is_err() { notice.set("Invalid nomenclature.".into()); return; }
                                                let mut s = store.write();
                                                match s.rename_category(&id_r, &lbl) {
                                                    Ok(()) => persist_store(&state, &s, &mut notice, "Suggestion renamed"),
                                                    Err(e) => notice.set(e),
                                                }
                                            },
                                            "Rename"
                                        }
                                        button { r#type: "button", class: "ribbon-btn", onclick: move |_| { let mut s = store.write(); if s.dismiss_category(&id_d).is_ok() { persist_store(&state, &s, &mut notice, "Suggestion dismissed"); } }, "Dismiss" }
                                    }
                                }
                            }
                        }
                    }
                }
            }

            section {
                class: "plane-card",
                h5 { "Multi-Entity Entry & Two-Category Pairwise Ceremony" }
                div {
                    class: "input-row",
                    select {
                        class: "input-field", value: "{entry_kind}", onchange: move |e| entry_kind.set(e.value()),
                        option { value: "natural_person", "NaturalPerson" }
                        option { value: "legal_org", "LegalOrganization" }
                        option { value: "software_agent", "SoftwareAgentInstrument (agent:software)" }
                        option { value: "place_ecosystem", "PlaceOrEcosystem" }
                        option { value: "device_apparatus", "PairedDeviceOrApparatus" }
                        option { value: "project_topic", "ProjectOrCivicsTopic" }
                    }
                    input { class: "input-field", value: "{entry_did}", placeholder: "did:qi:… (optional auto)", oninput: move |e| entry_did.set(e.value()) }
                    input { class: "input-field", value: "{entry_name}", placeholder: "Display name (UTF-8)…", oninput: move |e| entry_name.set(e.value()) }
                    input { class: "input-field", value: "{entry_ctx}", placeholder: "Entity context / bioregion…", oninput: move |e| entry_ctx.set(e.value()) }
                }
                div {
                    class: "input-row",
                    select {
                        class: "input-field", value: "{ceremony_kind}", onchange: move |e| ceremony_kind.set(e.value()),
                        option { value: "stranger", "StrangerZeroPriorHistory" }
                        option { value: "claimed", "ClaimedPriorConnection" }
                    }
                    input { class: "input-field", value: "{ceremony_ctx}", placeholder: "Ceremony channel or claimed context…", oninput: move |e| ceremony_ctx.set(e.value()) }
                    button {
                        r#type: "button", class: "sanctum-issue",
                        onclick: move |_| {
                            let name = entry_name().trim().to_string();
                            if name.is_empty() || validate_human_centric_host_nomenclature(&name).is_err() {
                                notice.set("Enter a valid Human-Centric display name.".into());
                                return;
                            }
                            let did = if entry_did().trim().is_empty() { format!("did:qi:{}", slugify(&name)) } else { entry_did().trim().to_string() };
                            let p_did = snap.sanctuary_principal.as_ref().map(|p| p.principal_did.clone()).unwrap_or_else(|| principal_did());
                            let subj = parse_subject_kind(&entry_kind(), &p_did, &entry_ctx());
                            let pw = EnumeratedIdentity {
                                pairwise_did: format!("did:qi:pair:{}", slugify(&did)),
                                context_label: ceremony_ctx().trim().to_string(),
                                signal_weights_bps: vec![6_000, 3_500],
                            };
                            let mut s = store.write();
                            if let Err(e) = s.upsert_entry(UserOrganisedEntry {
                                did: did.clone(), display_name: name.clone(), subject_kind: subj,
                                categories: vec!["people".into()], enumerated_identity: Some(pw.clone()),
                                relay: StoreAndForwardRelay::HomeHostAppliance,
                                verification_status: "SocialWebNet :4242 Ready".into(), active: true,
                            }) { notice.set(e); return; }
                            let ceremony = if ceremony_kind() == "claimed" {
                                ConnectionCeremonyKind::ClaimedPriorConnection {
                                    claimed_context: ceremony_ctx(), corroborating_digest_hex: "sanctuary-corroborated".into(), verified_against_sanctuary: true,
                                }
                            } else {
                                ConnectionCeremonyKind::StrangerZeroPriorHistory { discovery_channel: ceremony_ctx() }
                            };
                            match s.record_pairwise_connection(PairwiseConnectionRecord {
                                connection_id: format!("conn:{}", slugify(&did)), target_did: did.clone(),
                                enumerated_identity: pw, ceremony, relay: StoreAndForwardRelay::HomeHostAppliance, active: true,
                            }) {
                                Ok(bps) => {
                                    state.write().directory_contacts.push(format!("{name} · {did} · Noisy-OR {bps} bps"));
                                    entry_did.set(String::new());
                                    entry_name.set(String::new());
                                    persist_store(&state, &s, &mut notice, &format!("Recorded entry + pairwise ceremony ({bps} bps)"));
                                }
                                Err(e) => notice.set(e),
                            }
                        },
                        "Add Entity & Pairwise Ceremony"
                    }
                }
                ul {
                    for e in snap.entries.iter() {
                        li { key: "{e.did}", strong { "{e.display_name}" } " · {e.did} · {e.subject_kind.rdf_class_iri()}" }
                    }
                }
            }

            section {
                class: "plane-card",
                h5 { "GuardianshipRelation Attachment ({snap.guardianships.len()} active)" }
                div {
                    class: "input-row",
                    select {
                        class: "input-field", value: "{guard_regime}", onchange: move |e| guard_regime.set(e.value()),
                        option { value: "human_supported", "HumanSupportedAgency" }
                        option { value: "ecological_cultural", "EcologicalAndCulturalCustodianship" }
                        option { value: "collective_fiduciary", "CollectiveFiduciaryStewardship" }
                        option { value: "instrumental_apparatus", "InstrumentalApparatus" }
                    }
                    input { class: "input-field", value: "{guard_subject}", placeholder: "Subject DID…", oninput: move |e| guard_subject.set(e.value()) }
                    input { class: "input-field", value: "{guard_did}", placeholder: "Guardian DID…", oninput: move |e| guard_did.set(e.value()) }
                    input { class: "input-field", value: "{guard_basis}", placeholder: "Authority basis…", oninput: move |e| guard_basis.set(e.value()) }
                    button {
                        r#type: "button", class: "ribbon-btn",
                        onclick: move |_| {
                            let subj = guard_subject().trim().to_string();
                            let mut s = store.write();
                            match s.attach_guardianship(GuardianshipBinding {
                                relation_id: format!("grd:{}", slugify(&subj)), regime: parse_guardianship_regime(&guard_regime()),
                                guardian_dids: vec![guard_did().trim().into()], subject_did: subj,
                                authority_basis: guard_basis().trim().into(), quorum_threshold: 1,
                                control_stage: ControlStage::CoSigned, active: true,
                            }) {
                                Ok(()) => persist_store(&state, &s, &mut notice, "GuardianshipRelation attached"),
                                Err(e) => notice.set(e),
                            }
                        },
                        "Attach Guardianship"
                    }
                }
                for g in snap.guardianships.iter() {
                    p { key: "{g.relation_id}", class: "muted", "[{g.regime.rdf_class_iri()}] {g.subject_did} ← {g.guardian_dids.join(\", \")}" }
                }
            }

            section {
                class: "plane-card",
                h5 { "Semantic Instruments (collect != activate) & Personal Ontology" }
                div {
                    class: "input-row",
                    input { class: "input-field", value: "{inst_iri}", placeholder: "si:…", oninput: move |e| inst_iri.set(e.value()) }
                    input { class: "input-field", value: "{inst_title}", placeholder: "Instrument title…", oninput: move |e| inst_title.set(e.value()) }
                    button {
                        r#type: "button", class: "ribbon-btn",
                        onclick: move |_| {
                            let mut s = store.write();
                            match s.collect_instrument(MountedSemanticInstrument {
                                instrument_iri: inst_iri().trim().into(), title: inst_title().trim().into(),
                                version: "1.0.0".into(), collected: true, active: false,
                                concept_iris: vec![format!("urn:concept:{}", slugify(&inst_iri()))],
                                shacl_shape_iris: vec![], n3_rules: vec![], historical_entry_ids: vec![],
                            }) {
                                Ok(()) => persist_store(&state, &s, &mut notice, "Instrument collected (inactive until explicitly activated)"),
                                Err(e) => notice.set(e),
                            }
                        },
                        "Collect Instrument"
                    }
                }
                for inst in snap.instruments.iter() {
                    {
                        let (iri_a, iri_d, active) = (inst.instrument_iri.clone(), inst.instrument_iri.clone(), inst.active);
                        rsx! {
                            div {
                                key: "{iri_a}", class: "orb-sectors",
                                span { "{inst.title} ({iri_a}) — collected: {inst.collected}, active: {active}" }
                                button { r#type: "button", class: "ribbon-btn", onclick: move |_| { let mut s = store.write(); let res = if active { s.deactivate_instrument(&iri_d) } else { s.activate_instrument(&iri_a) }; match res { Ok(()) => persist_store(&state, &s, &mut notice, "Instrument activation updated"), Err(e) => notice.set(e) } }, if active { "Deactivate" } else { "Activate" } }
                            }
                        }
                    }
                }
                div {
                    class: "input-row",
                    input { class: "input-field", value: "{concept_iri}", placeholder: "urn:personal:…", oninput: move |e| concept_iri.set(e.value()) }
                    input { class: "input-field", value: "{concept_lang}", placeholder: "lang (en/mi/ar…)", oninput: move |e| concept_lang.set(e.value()) }
                    input { class: "input-field", value: "{concept_label}", placeholder: "UTF-8 label…", oninput: move |e| concept_label.set(e.value()) }
                    input { class: "input-field", value: "{concept_facet}", placeholder: "Facet tag…", oninput: move |e| concept_facet.set(e.value()) }
                    button {
                        r#type: "button", class: "sanctum-issue",
                        onclick: move |_| {
                            let lbl = concept_label().trim().to_string();
                            if validate_human_centric_host_nomenclature(&lbl).is_err() { notice.set("Invalid nomenclature.".into()); return; }
                            let mut labels = BTreeMap::new();
                            labels.insert(concept_lang().trim().to_string(), lbl);
                            let mut s = store.write();
                            match s.define_personal_concept(PersonalOntologyConcept {
                                concept_iri: concept_iri().trim().into(), labels, broader_iris: vec![],
                                facet_tags: vec![concept_facet().trim().into()], n3_lens_rule: None,
                            }) {
                                Ok(()) => persist_store(&state, &s, &mut notice, "Personal Ontology concept saved"),
                                Err(e) => notice.set(e),
                            }
                        },
                        "Define Personal Concept"
                    }
                }
                for c in snap.personal_concepts.iter() {
                    {
                        let summary = format!("{} · {:?} · facets: {:?}", c.concept_iri, c.labels, c.facet_tags);
                        rsx! { p { key: "{c.concept_iri}", class: "muted", "{summary}" } }
                    }
                }
            }
            if !status_text.is_empty() { p { class: "path", role: "status", "{status_text}" } }
        }
    }
}
