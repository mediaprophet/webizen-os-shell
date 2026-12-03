// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND 4.0

use std::path::PathBuf;

use aether::prelude::*;
use webizen_ua_os::directory_commons_host::{
    load_or_init_commons_snapshot, save_commons_snapshot, slugify, CommonsAndCurrenciesSnapshot,
    ObservationQuality, TrancheLicenseeKind, UnusedCreditDispositionKind, WorkScopeEntry,
    WorkScopeKind,
};
use webizen_ua_os::validate_human_centric_host_nomenclature;

use crate::state::{session, ShellState};

fn resolve_storage(state: &Signal<ShellState>) -> Option<PathBuf> {
    session().map(|s| s.host.storage.clone()).or_else(|| {
        let raw = state.read().storage_display.clone();
        (!raw.trim().is_empty()).then(|| PathBuf::from(raw))
    })
}

fn persist_commons(
    state: &Signal<ShellState>,
    snap: &CommonsAndCurrenciesSnapshot,
    notice: &mut Signal<String>,
    ok_msg: &str,
) {
    if let Some(root) = resolve_storage(state) {
        match save_commons_snapshot(&root, snap) {
            Ok(()) => notice.set(format!("{ok_msg} (persisted to commons_and_currencies.json)")),
            Err(err) => notice.set(format!("Save error: {err}")),
        }
    } else {
        notice.set(format!("{ok_msg} (in-memory preview)"));
    }
}

fn format_cents_aud(cents: i64) -> String {
    let abs = cents.unsigned_abs();
    let sign = if cents < 0 { "-" } else { "" };
    format!("{sign}${}.{:02} AUD ({cents} cents)", abs / 100, abs % 100)
}

#[component]
pub fn WorkScopesAndFoundationalTranchePanel(state: Signal<ShellState>) -> Element {
    let mut commons = use_signal(|| match resolve_storage(&state) {
        Some(root) => load_or_init_commons_snapshot(&root),
        None => CommonsAndCurrenciesSnapshot::seeded_default(None),
    });
    let mut active_filter = use_signal(|| "all".to_string());
    let mut new_scope_kind = use_signal(|| "inquiry".to_string());
    let mut new_title = use_signal(String::new);
    let mut new_summary = use_signal(String::new);
    let mut new_statute_uri = use_signal(|| "https://civics.au/inquiry/".to_string());
    let mut settlement_cents_input = use_signal(|| "250000".to_string());
    let mut disburse_cents_input = use_signal(|| "100000".to_string());
    let mut notice = use_signal(String::new);

    let snap = commons.read().clone();
    let filter = active_filter();
    let filtered_scopes: Vec<_> = snap
        .work_scopes
        .iter()
        .filter(|w| match filter.as_str() {
            "defined" => matches!(w.scope_kind, WorkScopeKind::DefinedProject),
            "group" => matches!(w.scope_kind, WorkScopeKind::GroupWork),
            "inquiry" => matches!(w.scope_kind, WorkScopeKind::TopicOrServicePatternInquiry { .. }),
            _ => true,
        })
        .cloned()
        .collect();
    let status_text = notice.read().clone();

    rsx! {
        section {
            class: "id-list",
            h4 { "Work Scopes (DefinedProject · GroupWork · Civics Topic/Service-Pattern Inquiry)" }
            div {
                class: "volume-subtabs",
                button { r#type: "button", class: if filter == "all" { "ribbon-btn active" } else { "ribbon-btn" }, onclick: move |_| active_filter.set("all".into()), "All Scopes ({snap.work_scopes.len()})" }
                button { r#type: "button", class: if filter == "defined" { "ribbon-btn active" } else { "ribbon-btn" }, onclick: move |_| active_filter.set("defined".into()), "DefinedProject" }
                button { r#type: "button", class: if filter == "group" { "ribbon-btn active" } else { "ribbon-btn" }, onclick: move |_| active_filter.set("group".into()), "GroupWork" }
                button { r#type: "button", class: if filter == "inquiry" { "ribbon-btn active" } else { "ribbon-btn" }, onclick: move |_| active_filter.set("inquiry".into()), "Topic / Service-Pattern Inquiry" }
            }
            div {
                class: "plane-grid",
                for scope in filtered_scopes {
                    {
                        let iri = scope.scope_kind.rdf_class_iri();
                        let poet_ref = scope.poet_cml_ref.clone().unwrap_or_else(|| "none".into());
                        let wf_ref = scope.wellfair_ref.clone().unwrap_or_else(|| "none".into());
                        rsx! {
                            article {
                                key: "{scope.scope_id}", class: "plane-card",
                                h5 { "{scope.title}" }
                                p { class: "muted", "{iri}" }
                                p { "{scope.summary}" }
                                p { class: "muted", "Poet CML: {poet_ref} · WellFair: {wf_ref}" }
                                if let WorkScopeKind::TopicOrServicePatternInquiry { target_statute_or_service_uri, contested_institutional_claims, .. } = &scope.scope_kind {
                                    if let Some(uri) = target_statute_or_service_uri {
                                        p { class: "path", "Target Statute / Service: {uri}" }
                                    }
                                    for claim in contested_institutional_claims.iter() {
                                        p { class: "muted", "Contested claim: {claim}" }
                                    }
                                }
                            }
                        }
                    }
                }
            }
            div {
                class: "input-row",
                select {
                    class: "input-field", value: "{new_scope_kind}", onchange: move |e| new_scope_kind.set(e.value()),
                    option { value: "inquiry", "TopicOrServicePatternInquiry (Civics)" }
                    option { value: "defined", "DefinedProject" }
                    option { value: "group", "GroupWork" }
                }
                input { class: "input-field", value: "{new_title}", placeholder: "Scope title (UTF-8)…", oninput: move |e| new_title.set(e.value()) }
                input { class: "input-field", value: "{new_summary}", placeholder: "Summary…", oninput: move |e| new_summary.set(e.value()) }
                input { class: "input-field", value: "{new_statute_uri}", placeholder: "Statute / service URI…", oninput: move |e| new_statute_uri.set(e.value()) }
                button {
                    r#type: "button", class: "sanctum-issue",
                    onclick: move |_| {
                        let (title, summary) = (new_title().trim().to_string(), new_summary().trim().to_string());
                        if title.is_empty() || validate_human_centric_host_nomenclature(&title).is_err() {
                            notice.set("Enter a valid Human-Centric work scope title.".into());
                            return;
                        }
                        let kind = match new_scope_kind().as_str() {
                            "defined" => WorkScopeKind::DefinedProject,
                            "group" => WorkScopeKind::GroupWork,
                            _ => WorkScopeKind::TopicOrServicePatternInquiry {
                                target_statute_or_service_uri: (!new_statute_uri().trim().is_empty()).then(|| new_statute_uri().trim().into()),
                                contested_institutional_claims: Vec::new(),
                                poet_wellfair_evidence_refs: vec!["poet:cml:inquiry".into(), "wellfair:portal:case".into()],
                            },
                        };
                        let mut c = commons.write();
                        match c.add_work_scope(WorkScopeEntry {
                            scope_id: format!("scope:{}", slugify(&title)), title, summary,
                            scope_kind: kind, poet_cml_ref: Some("poet:cml:linked".into()), wellfair_ref: Some("wellfair:portal:linked".into()),
                        }) {
                            Ok(()) => { new_title.set(String::new()); new_summary.set(String::new()); persist_commons(&state, &c, &mut notice, "Work scope registered"); }
                            Err(e) => notice.set(e),
                        }
                    },
                    "Add Work Scope"
                }
            }

            h4 { "FoundationalBootstrappingTranche (LegalPerson Pay-Down · Pool Funded != Contributor Paid)" }
            for (idx, t) in snap.foundational_tranches.iter().enumerate() {
                {
                    let total = format_cents_aud(t.total_obligation_cents());
                    let settled = format_cents_aud(t.settled_by_legal_persons_cents);
                    let disbursed = format_cents_aud(t.disbursed_to_beneficiaries_cents);
                    let undisbursed = format_cents_aud(t.undisbursed_settled_cents());
                    let remaining = format_cents_aud(t.remaining_collectible_cents());
                    let ready = t.is_ready_for_commons_transition();
                    let repos = t.predecessor_repositories.join(", ");
                    let payouts = t.allocate_beneficiary_payouts_cents(t.undisbursed_settled_cents()).unwrap_or_default();
                    rsx! {
                        article {
                            key: "{t.tranche_id}", class: "vault-status-card",
                            h5 { "{t.title}" }
                            p { class: "muted", "Repositories: {repos} · NaturalPerson fee: $0.00 AUD" }
                            p { "Total Obligation: {total} · Remaining Collectible (LegalPerson): {remaining}" }
                            p { "Settled by LegalPersons: {settled} · Disbursed to Beneficiaries: {disbursed} · Undisbursed Held: {undisbursed}" }
                            p { strong { if ready { "Stage 9 Commons Transition: READY" } else { "Stage 9 Commons Transition: HELD (Pool Funded != Contributor Paid)" } } }
                            for (did, share) in payouts {
                                {
                                    let share_str = format_cents_aud(share);
                                    rsx! { p { class: "muted", "Banker-rounded undisbursed share -> {did}: {share_str}" } }
                                }
                            }
                            div {
                                class: "input-row",
                                input { class: "input-field", inputmode: "numeric", value: "{settlement_cents_input}", placeholder: "LegalPerson settlement cents…", oninput: move |e| settlement_cents_input.set(e.value()) }
                                button {
                                    r#type: "button", class: "sanctum-issue",
                                    onclick: move |_| {
                                        let Ok(amt) = settlement_cents_input().trim().parse::<i64>() else { notice.set("Enter integer cents.".into()); return; };
                                        let mut c = commons.write();
                                        let res = c.foundational_tranches[idx].record_legal_person_settlement(TrancheLicenseeKind::LegalPersonCommercial, amt);
                                        match res {
                                            Ok(accepted) => { c.refresh_currency_counts(); persist_commons(&state, &c, &mut notice, &format!("Recorded LegalPerson settlement of {}", format_cents_aud(accepted))); }
                                            Err(e) => notice.set(e),
                                        }
                                    },
                                    "Record LegalPerson Pay-Down"
                                }
                                input { class: "input-field", inputmode: "numeric", value: "{disburse_cents_input}", placeholder: "Beneficiary payout cents…", oninput: move |e| disburse_cents_input.set(e.value()) }
                                button {
                                    r#type: "button", class: "ribbon-btn",
                                    onclick: move |_| {
                                        let Ok(amt) = disburse_cents_input().trim().parse::<i64>() else { notice.set("Enter integer cents.".into()); return; };
                                        let mut c = commons.write();
                                        let res = c.foundational_tranches[idx].record_beneficiary_disbursement(amt);
                                        match res {
                                            Ok(paid) => { c.refresh_currency_counts(); persist_commons(&state, &c, &mut notice, &format!("Disbursed {} to beneficiaries", format_cents_aud(paid))); }
                                            Err(e) => notice.set(e),
                                        }
                                    },
                                    "Disburse to Beneficiaries"
                                }
                            }
                        }
                    }
                }
            }
            if !status_text.is_empty() { p { class: "path", role: "status", "{status_text}" } }
        }
    }
}

#[component]
pub fn OntologicalCurrenciesAndMetersPanel(state: Signal<ShellState>) -> Element {
    let mut commons = use_signal(|| match resolve_storage(&state) {
        Some(root) => load_or_init_commons_snapshot(&root),
        None => CommonsAndCurrenciesSnapshot::seeded_default(None),
    });
    let mut draw_cents_input = use_signal(|| "5000".to_string());
    let mut pool_id_input = use_signal(|| "pool:community-grounds".to_string());
    let mut notice = use_signal(String::new);

    let snap = commons.read().clone();
    let status_text = notice.read().clone();

    rsx! {
        section {
            class: "id-list",
            h4 { "Six Disjoint Ontological Currency Classes (ontological-currencies.n3)" }
            div {
                class: "plane-grid",
                for cur in snap.ontological_currencies.iter() {
                    article {
                        key: "{cur.iri}", class: "plane-card",
                        h5 { "{cur.class_name} ({cur.active_count})" }
                        p { class: "path", "{cur.iri}" }
                        p { "{cur.role_summary}" }
                        p { class: "muted", "Firewall: {cur.unit_firewall_rule}" }
                    }
                }
            }

            h4 { "Live :{snap.qdnf_port} Five Orthogonal Pre-Billing Meters (Unknown != 0 · Rejected: {snap.unknown_rejected_count})" }
            div {
                class: "plane-grid",
                for m in snap.meters.iter() {
                    {
                        let code_ok = m.kind_code.clone();
                        let code_unk = m.kind_code.clone();
                        rsx! {
                            article {
                                key: "{m.kind_code}", class: "plane-card",
                                h5 { "{m.label}" }
                                p { "{m.milli_units} milli-units · quality: {m.quality} · observed: {m.observed}" }
                                p { class: "muted", "{m.iri}" }
                                div {
                                    class: "orb-sectors",
                                    button { r#type: "button", class: "ribbon-btn", onclick: move |_| { let mut c = commons.write(); match c.record_meter_observation(&code_ok, 100, ObservationQuality::Measured) { Ok(()) => persist_commons(&state, &c, &mut notice, "Recorded measured +100 milli-units"), Err(e) => notice.set(e) } }, "+100 Measured" }
                                    button { r#type: "button", class: "ribbon-btn", onclick: move |_| { let mut c = commons.write(); if let Err(e) = c.record_meter_observation(&code_unk, 0, ObservationQuality::Unknown) { persist_commons(&state, &c, &mut notice, &e); } }, "Test Unknown (!= 0)" }
                                }
                            }
                        }
                    }
                }
            }

            h4 { "ProviderAllocationCredit (Zero Overdraft · Return / CarryForward / DelegateToCommonsPool)" }
            div {
                class: "input-row",
                input { class: "input-field", inputmode: "numeric", value: "{draw_cents_input}", placeholder: "Drawdown cents…", oninput: move |e| draw_cents_input.set(e.value()) }
                input { class: "input-field", value: "{pool_id_input}", placeholder: "Commons pool ID for delegation…", oninput: move |e| pool_id_input.set(e.value()) }
            }
            for (idx, pac) in snap.provider_credits.iter().enumerate() {
                {
                    let rem = format_cents_aud(pac.remaining_cents());
                    let auth = format_cents_aud(pac.authorized_backing_cents);
                    let drawn = format_cents_aud(pac.drawn_cents);
                    rsx! {
                        article {
                            key: "{pac.credit_id}", class: "vault-status-card",
                            h5 { "{pac.credit_id} · Period {pac.period_id} (closed: {pac.closed})" }
                            p { class: "muted", "Provider: {pac.provider_did}" }
                            p { "Authorized Backing: {auth} · Drawn: {drawn} · Remaining: {rem}" }
                            div {
                                class: "orb-sectors",
                                button { r#type: "button", class: "sanctum-issue", disabled: pac.closed, onclick: move |_| { let Ok(amt) = draw_cents_input().trim().parse::<i64>() else { notice.set("Enter integer cents.".into()); return; }; let mut c = commons.write(); match c.provider_credits[idx].draw_cents(amt) { Ok(()) => { c.refresh_currency_counts(); persist_commons(&state, &c, &mut notice, "Drawdown recorded"); } Err(e) => notice.set(e) } }, "Draw Credit" }
                                button { r#type: "button", class: "ribbon-btn", disabled: pac.closed, onclick: move |_| { let mut c = commons.write(); match c.provider_credits[idx].reconcile(UnusedCreditDispositionKind::CarryForward, None) { Ok(r) => { c.refresh_currency_counts(); persist_commons(&state, &c, &mut notice, &format!("Carried forward {}", format_cents_aud(r))); } Err(e) => notice.set(e) } }, "CarryForward" }
                                button { r#type: "button", class: "ribbon-btn", disabled: pac.closed, onclick: move |_| { let mut c = commons.write(); match c.provider_credits[idx].reconcile(UnusedCreditDispositionKind::ReturnToProvider, None) { Ok(r) => { c.refresh_currency_counts(); persist_commons(&state, &c, &mut notice, &format!("Returned {} to provider", format_cents_aud(r))); } Err(e) => notice.set(e) } }, "ReturnToProvider" }
                                button { r#type: "button", class: "ribbon-btn", disabled: pac.closed, onclick: move |_| { let pid = pool_id_input().trim().to_string(); let mut c = commons.write(); match c.provider_credits[idx].reconcile(UnusedCreditDispositionKind::DelegateToCommonsPool, Some(pid)) { Ok(r) => { c.refresh_currency_counts(); persist_commons(&state, &c, &mut notice, &format!("Delegated {} to commons pool", format_cents_aud(r))); } Err(e) => notice.set(e) } }, "DelegateToCommonsPool" }
                            }
                        }
                    }
                }
            }
            if !status_text.is_empty() { p { class: "path", role: "status", "{status_text}" } }
        }
    }
}
