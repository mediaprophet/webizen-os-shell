// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND 4.0

//! Host adapter wiring `.q42` User-Organised Relational Directory, `SocialWebNet` pairwise
//! ceremonies, Civics topic scopes, `FoundationalBootstrappingTranche`, `:4242` 5-meter
//! telemetry, `ProviderAllocationCredit`, and the 6 Ontological Currency classes (`WP-NP-07`).

use std::net::{IpAddr, Ipv4Addr};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};

use crate::host_stewardship::validate_human_centric_host_nomenclature;
pub use qualia_client_core::directory::{
    slugify, ApparatusKind, ConnectionCeremonyKind, ControlStage, CurationStatus,
    DirectoryAssetReadinessGate, DirectoryAssetReadinessReceipt, DirectoryCategory,
    DirectorySubjectKind, EnumeratedIdentity, GuardianshipBinding, GuardianshipRegimeKind,
    MountedSemanticInstrument, PairwiseConnectionRecord, PersonalOntologyConcept,
    SanctuaryPrincipalRecord, StarterSuggestion, StoreAndForwardRelay,
    UserOrganisedDirectoryStore, UserOrganisedEntry, WorkScopeKind as DirectoryWorkScopeKind,
};
pub use qualia_cooperative_core::{
    div_round_bankers, FoundationalBootstrappingTranche, TrancheLicenseeKind, WorkScopeKind,
};
pub use qualia_core_db::net::qdnf::authority::ObservationQuality;
pub use qualia_core_db::net::qdnf::economics::meters::{meter_admits_service, MeterKind, MeterReading};
use qualia_core_db::p2p::social_webnet::SocialWebNet;
use qualia_core_db::p2p::wireguard_userspace::generate_keypair;
use qualia_core_db::q_hash;
use qualia_core_db::services::daemon_qdnf_meters::{
    meter_kind_iri, meter_kind_name, quality_name, OrthogonalMeterLedger, ALL_METER_KINDS,
};

pub const SANCTUARY_DIRECTORY_Q42_REL_PATH: &str = "directory/sanctuary_directory.q42";
pub const COMMONS_AND_CURRENCIES_REL_PATH: &str = "commons/commons_and_currencies.json";

fn unix_now_secs() -> u64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0)
}
pub fn sanctuary_directory_q42_path(storage: &Path) -> PathBuf { storage.join(SANCTUARY_DIRECTORY_Q42_REL_PATH) }
pub fn commons_snapshot_path(storage: &Path) -> PathBuf { storage.join(COMMONS_AND_CURRENCIES_REL_PATH) }

pub fn load_or_init_sanctuary_directory(storage: &Path) -> UserOrganisedDirectoryStore {
    UserOrganisedDirectoryStore::load_q42(&sanctuary_directory_q42_path(storage))
        .unwrap_or_else(|_| UserOrganisedDirectoryStore::new(unix_now_secs()))
}

pub fn save_sanctuary_directory(storage: &Path, store: &UserOrganisedDirectoryStore) -> Result<(), String> {
    let mut updated = store.clone();
    updated.updated_at_unix = unix_now_secs().max(store.updated_at_unix);
    updated.save_q42(&sanctuary_directory_q42_path(storage))
}

/// Hard Turn 1D gate: non-scratch asset creation requires an active NaturalPerson
/// Sanctuary Principal and an active Directory relation, scope, or stewardship attestation.
pub fn check_os_shell_asset_creation_readiness(
    storage: &Path,
    target_scope_id: Option<&str>,
    is_ephemeral_scratch: bool,
) -> Result<DirectoryAssetReadinessReceipt, String> {
    DirectoryAssetReadinessGate::evaluate(&load_or_init_sanctuary_directory(storage), target_scope_id, is_ephemeral_scratch)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TwoPartySocialWebnetReceipt {
    pub connection_id: String, pub party_a_did: String, pub party_b_did: String,
    pub party_a_wg_pubkey_hex: String, pub party_b_wg_pubkey_hex: String,
    pub party_a_endpoint: String, pub party_b_endpoint: String,
    pub party_a_noisy_or_bps: u32, pub party_b_noisy_or_bps: u32,
    pub qdnf_port: u16, pub persisted_to_q42: bool,
}

fn ensure_did_qi(did: &str) -> String {
    let t = did.trim();
    if t.starts_with("did:") { t.to_string() } else { format!("did:qi:{}", slugify(t)) }
}

/// Completes a pairwise `did:qi` ceremony across two local storage roots over
/// `SocialWebNet` WireGuard mesh + `:4242` metadata and persists both `.q42` directories.
#[allow(clippy::too_many_arguments)]
pub fn complete_two_party_social_webnet_ceremony(
    storage_a: &Path, storage_b: &Path, party_a_did: &str, party_a_name: &str,
    party_b_did: &str, party_b_name: &str, ceremony: ConnectionCeremonyKind,
    relay: StoreAndForwardRelay, qdnf_port: u16,
) -> Result<TwoPartySocialWebnetReceipt, String> {
    for text in [party_a_did, party_a_name, party_b_did, party_b_name] {
        validate_human_centric_host_nomenclature(text)?;
        if text.trim().is_empty() { return Err("Pairwise ceremony requires non-empty DIDs and display names".into()); }
    }
    let (did_a, did_b) = (ensure_did_qi(party_a_did), ensure_did_qi(party_b_did));
    if did_a == did_b { return Err("Pairwise SocialWebNet ceremony requires two distinct parties".into()); }
    let (keys_a, keys_b) = (generate_keypair(), generate_keypair());
    let (pub_a, pub_b) = (keys_a.public_hex(), keys_b.public_hex());
    let mut mesh_a = SocialWebNet::new(keys_a, IpAddr::V4(Ipv4Addr::LOCALHOST), Some(Duration::from_millis(25)));
    let mut mesh_b = SocialWebNet::new(keys_b, IpAddr::V4(Ipv4Addr::LOCALHOST), Some(Duration::from_millis(25)));
    let addr_a = mesh_a.add_peer(&did_b, &pub_b, None)?;
    let addr_b = mesh_b.add_peer(&did_a, &pub_a, Some(addr_a))?;
    mesh_a.set_peer_endpoint(&did_b, addr_b)?;
    if !mesh_a.peers().iter().any(|p| p == &did_b) || !mesh_b.peers().iter().any(|p| p == &did_a) {
        return Err("SocialWebNet peer registration failed".into());
    }
    let conn_id = format!("conn:socialwebnet:{:016x}", q_hash(&format!("{did_a}:{did_b}")));
    let (mut store_a, mut store_b) = (load_or_init_sanctuary_directory(storage_a), load_or_init_sanctuary_directory(storage_b));
    if store_a.sanctuary_principal.is_none() { store_a.set_sanctuary_principal(&did_a, party_a_name.trim(), true, true); }
    if store_b.sanctuary_principal.is_none() { store_b.set_sanctuary_principal(&did_b, party_b_name.trim(), true, true); }
    let mk_ei = |tag: &str, pk: &str| EnumeratedIdentity {
        pairwise_did: format!("did:qi:pair:{:012x}", q_hash(&format!("{tag}:{pk}"))),
        context_label: format!("socialwebnet:{qdnf_port}:wg:{}", &pk[..12]),
        signal_weights_bps: vec![6_500, 3_500],
    };
    let (ei_b, ei_a) = (mk_ei(&format!("a->{did_b}"), &pub_b), mk_ei(&format!("b->{did_a}"), &pub_a));
    let status = format!("SocialWebNet WG:{qdnf_port} Paired");
    store_a.upsert_entry(UserOrganisedEntry {
        did: did_b.clone(), display_name: party_b_name.trim().into(), subject_kind: DirectorySubjectKind::NaturalPerson,
        categories: vec!["people".into()], enumerated_identity: Some(ei_b.clone()), relay, verification_status: status.clone(), active: true,
    })?;
    store_b.upsert_entry(UserOrganisedEntry {
        did: did_a.clone(), display_name: party_a_name.trim().into(), subject_kind: DirectorySubjectKind::NaturalPerson,
        categories: vec!["people".into()], enumerated_identity: Some(ei_a.clone()), relay, verification_status: status, active: true,
    })?;
    let bps_a = store_a.record_pairwise_connection(PairwiseConnectionRecord {
        connection_id: conn_id.clone(), target_did: did_b.clone(), enumerated_identity: ei_b, ceremony: ceremony.clone(), relay, active: true,
    })?;
    let bps_b = store_b.record_pairwise_connection(PairwiseConnectionRecord {
        connection_id: conn_id.clone(), target_did: did_a.clone(), enumerated_identity: ei_a, ceremony, relay, active: true,
    })?;
    save_sanctuary_directory(storage_a, &store_a)?;
    save_sanctuary_directory(storage_b, &store_b)?;
    let _ = UserOrganisedDirectoryStore::load_q42(&sanctuary_directory_q42_path(storage_a))?;
    let _ = UserOrganisedDirectoryStore::load_q42(&sanctuary_directory_q42_path(storage_b))?;
    Ok(TwoPartySocialWebnetReceipt {
        connection_id: conn_id, party_a_did: did_a, party_b_did: did_b,
        party_a_wg_pubkey_hex: pub_a, party_b_wg_pubkey_hex: pub_b,
        party_a_endpoint: addr_a.to_string(), party_b_endpoint: addr_b.to_string(),
        party_a_noisy_or_bps: bps_a, party_b_noisy_or_bps: bps_b, qdnf_port, persisted_to_q42: true,
    })
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WorkScopeEntry {
    pub scope_id: String, pub title: String, pub summary: String,
    pub scope_kind: WorkScopeKind, pub poet_cml_ref: Option<String>, pub wellfair_ref: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OrthogonalMeterSnapshot {
    pub kind_code: String, pub label: String, pub iri: String,
    pub milli_units: u64, pub quality: String, pub observed: bool, pub admits_service: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum UnusedCreditDispositionKind { ReturnToProvider, CarryForward, DelegateToCommonsPool }

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderAllocationCreditRecord {
    pub credit_id: String, pub provider_did: String, pub period_id: String,
    pub authorized_backing_cents: i64, pub drawn_cents: i64,
    pub disposition: UnusedCreditDispositionKind, pub delegated_to_pool_id: Option<String>, pub closed: bool,
}

impl ProviderAllocationCreditRecord {
    pub const fn remaining_cents(&self) -> i64 {
        let rem = self.authorized_backing_cents.saturating_sub(self.drawn_cents);
        if rem > 0 { rem } else { 0 }
    }
    pub fn draw_cents(&mut self, amount_cents: i64) -> Result<(), String> {
        if self.closed { return Err("ProviderAllocationCredit period is already closed".into()); }
        if amount_cents <= 0 { return Err("Drawdown amount must be positive integer cents".into()); }
        if amount_cents > self.remaining_cents() { return Err("Zero-overdraft rule: drawdown exceeds remaining authorized backing".into()); }
        self.drawn_cents = self.drawn_cents.saturating_add(amount_cents);
        Ok(())
    }
    pub fn reconcile(&mut self, disposition: UnusedCreditDispositionKind, pool_id: Option<String>) -> Result<i64, String> {
        if self.closed { return Err("ProviderAllocationCredit period is already closed".into()); }
        if disposition == UnusedCreditDispositionKind::DelegateToCommonsPool && pool_id.as_deref().unwrap_or("").trim().is_empty() {
            return Err("DelegateToCommonsPool requires a target commons pool ID".into());
        }
        let remainder = self.remaining_cents();
        self.disposition = disposition;
        self.delegated_to_pool_id = pool_id;
        if disposition == UnusedCreditDispositionKind::CarryForward {
            self.authorized_backing_cents = remainder;
            self.drawn_cents = 0;
        } else {
            self.closed = true;
        }
        Ok(remainder)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OntologicalCurrencyClassInfo {
    pub iri: String, pub class_name: String, pub role_summary: String,
    pub unit_firewall_rule: String, pub active_count: usize,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CommonsAndCurrenciesSnapshot {
    pub work_scopes: Vec<WorkScopeEntry>, pub foundational_tranches: Vec<FoundationalBootstrappingTranche>,
    pub qdnf_port: u16, pub meters: Vec<OrthogonalMeterSnapshot>, pub unknown_rejected_count: u64,
    pub provider_credits: Vec<ProviderAllocationCreditRecord>, pub ontological_currencies: Vec<OntologicalCurrencyClassInfo>,
}

fn meter_display_label(kind: MeterKind) -> &'static str {
    match kind {
        MeterKind::EnergyJoules => "Energy (milli-Joules)",
        MeterKind::TimeSeconds => "Time (milli-Seconds)",
        MeterKind::TypedCompute => "Typed Compute (milli-Ops)",
        MeterKind::ByteTime => "Storage Byte-Time (milli-Units)",
        MeterKind::NetBytes => "Network Transfer (milli-Bytes)",
    }
}

fn snapshot_meters(ledger: &OrthogonalMeterLedger) -> Vec<OrthogonalMeterSnapshot> {
    ALL_METER_KINDS.iter().map(|&kind| {
        let s = ledger.slot(kind);
        OrthogonalMeterSnapshot {
            kind_code: meter_kind_name(kind).into(), label: meter_display_label(kind).into(),
            iri: meter_kind_iri(kind).into(), milli_units: s.reading.milli_units,
            quality: quality_name(s.reading.quality).into(), observed: s.observed,
            admits_service: meter_admits_service(s.reading).is_ok(),
        }
    }).collect()
}

fn build_currency_classes(
    meters: &[OrthogonalMeterSnapshot], scopes: &[WorkScopeEntry],
    tranches: &[FoundationalBootstrappingTranche], credits: &[ProviderAllocationCreditRecord],
) -> Vec<OntologicalCurrencyClassInfo> {
    let mk = |iri: &str, name: &str, role: &str, rule: &str, count: usize| OntologicalCurrencyClassInfo {
        iri: iri.into(), class_name: name.into(), role_summary: role.into(), unit_firewall_rule: rule.into(), active_count: count,
    };
    vec![
        mk("oc:ResourceObservationUnit", "Resource Observation Unit", "Non-monetary :4242 meter observations (EnergyJoules, TimeSeconds, TypedCompute, ByteTime, NetBytes).", "Unknown != 0; never creates automatic personal debt.", meters.iter().filter(|m| m.observed).count()),
        mk("oc:ContributionProvenanceUnit", "Contribution Provenance Unit", "Non-tradable moral-rights & effort/R&D lineage binding Principal did:qi, WorkScope & .qar refs.", "Authorship stays with natural-person Principal; never currency.", scopes.len()),
        mk("oc:FiniteRecoveryShare", "Finite Recovery Share", "Self-extinguishing Permissive Commons recovery share (S + W + H <= T) for Tranche/Project pools.", "Pool Funded != Contributor Paid; retires on payout.", tranches.len()),
        mk("oc:ProviderAllocationCredit", "Provider Allocation Credit", "Pre-funded allowance bounded to authorized backing (ReturnToProvider / CarryForward / DelegateToCommonsPool).", "Zero overdraft; unused credit stays provider-attributed.", credits.len()),
        mk("oc:ScopedEntitlementVoucher", "Scoped Entitlement Voucher", "Purpose-scoped ODRL/SHACL humanitarian/welfare voucher or bilateral mutual-credit unit.", "Purpose-locked; never converts into personal debt.", scopes.iter().filter(|s| s.scope_kind.is_civics_inquiry()).count()),
        mk("oc:FiduciarySettlementUnit", "Fiduciary Settlement Unit", "Settled monetary/asset unit keyed to TreasuryAccountPurpose and .q42j / rail finality.", "Integer minor-unit cents + div_round_bankers; never float.", tranches.iter().filter(|t| t.disbursed_to_beneficiaries_cents > 0).count()),
    ]
}

impl CommonsAndCurrenciesSnapshot {
    pub fn seeded_default(storage: Option<&Path>) -> Self {
        let storage_str = storage.map(|p| p.to_string_lossy().to_string()).unwrap_or_default();
        let did_hash = q_hash("did:qi:local-sanctuary");
        let ledger = if !storage_str.is_empty() {
            OrthogonalMeterLedger::load_from_q42j(&storage_str, did_hash).unwrap_or_else(|_| OrthogonalMeterLedger::new_boot(did_hash))
        } else { OrthogonalMeterLedger::new_boot(did_hash) };
        let meters = snapshot_meters(&ledger);
        let work_scopes = vec![
            WorkScopeEntry {
                scope_id: "scope:inquiry:addressing-homelessness".into(),
                title: "Addressing Homelessness & Safe Sanctuary Service-Pattern Inquiry".into(),
                summary: "Community civics inquiry examining where housing statutes, waitlist churn, and public service patterns fail lived reality, linking Poet CML & WellFair.".into(),
                scope_kind: WorkScopeKind::TopicOrServicePatternInquiry {
                    target_statute_or_service_uri: Some("https://civics.au/inquiry/addressing-homelessness-service-patterns".into()),
                    contested_institutional_claims: vec!["Waitlist attrition misread as resolved housing need".into(), "Fragmented intake delays trauma-informed housing placement".into()],
                    poet_wellfair_evidence_refs: vec!["poet:cml:homelessness-service-patterns".into(), "wellfair:portal:housing-safety".into()],
                },
                poet_cml_ref: Some("poet:cml:homelessness-service-patterns".into()),
                wellfair_ref: Some("wellfair:portal:housing-safety".into()),
            },
            WorkScopeEntry {
                scope_id: "scope:project:qualiadb-os-shell".into(), title: "QualiaDB & Webizen OS-Shell Native Stack".into(),
                summary: "Defined engineering project under Regime A SelfExtinguishingCommonsProfile ($0 natural persons; LegalPerson pay-down).".into(),
                scope_kind: WorkScopeKind::DefinedProject, poet_cml_ref: Some("poet:project:qualiadb-os-shell".into()), wellfair_ref: None,
            },
            WorkScopeEntry {
                scope_id: "scope:group:community-grounds-guild".into(), title: "Community Grounds & Regional Commons Guild".into(),
                summary: "Group work coordinating shared solar microgrid, local edge hosting, and mutual-aid stewardship.".into(),
                scope_kind: WorkScopeKind::GroupWork, poet_cml_ref: None, wellfair_ref: Some("wellfair:portal:multidisciplinary-coordination".into()),
            },
        ];
        let foundational_tranches = vec![FoundationalBootstrappingTranche {
            tranche_id: "tranche:foundational-qualia-webizen-1998-2026".into(),
            title: "Multi-Decade Foundational Architecture & R&D Pool (Timothy Charles Holborn & Collaborators)".into(),
            predecessor_repositories: vec!["qualiaDB".into(), "webizen".into(), "Aether".into(), "Etalon".into(), "Poet".into()],
            valued_historical_effort_cents: 45_000_000, valued_equipment_and_subscription_cents: 5_000_000,
            beneficiary_shares_bps: vec![("did:qi:principal:timothy-holborn".into(), 7_500), ("did:qi:pool:foundational-collaborators".into(), 2_500)],
            settled_by_legal_persons_cents: 12_500_000, disbursed_to_beneficiaries_cents: 10_000_000,
        }];
        let provider_credits = vec![ProviderAllocationCreditRecord {
            credit_id: "pac:sanctuary-compute-p1".into(), provider_did: "did:qi:provider:community-grounds-coop".into(),
            period_id: "2026-Q4".into(), authorized_backing_cents: 50_000, drawn_cents: 12_000,
            disposition: UnusedCreditDispositionKind::CarryForward, delegated_to_pool_id: None, closed: false,
        }];
        let ontological_currencies = build_currency_classes(&meters, &work_scopes, &foundational_tranches, &provider_credits);
        Self { work_scopes, foundational_tranches, qdnf_port: 4242, meters, unknown_rejected_count: ledger.unknown_rejected_count, provider_credits, ontological_currencies }
    }

    pub fn refresh_currency_counts(&mut self) {
        self.ontological_currencies = build_currency_classes(&self.meters, &self.work_scopes, &self.foundational_tranches, &self.provider_credits);
    }

    pub fn add_work_scope(&mut self, entry: WorkScopeEntry) -> Result<(), String> {
        validate_human_centric_host_nomenclature(&entry.title)?;
        validate_human_centric_host_nomenclature(&entry.summary)?;
        if entry.scope_id.trim().is_empty() || entry.title.trim().is_empty() { return Err("Work scope ID and title cannot be empty".into()); }
        self.work_scopes.retain(|w| w.scope_id != entry.scope_id);
        self.work_scopes.push(entry);
        self.refresh_currency_counts();
        Ok(())
    }

    pub fn record_meter_observation(&mut self, kind_code: &str, milli_units: u64, quality: ObservationQuality) -> Result<(), String> {
        let kind = match kind_code {
            "energy_joules" => MeterKind::EnergyJoules, "time_seconds" => MeterKind::TimeSeconds,
            "typed_compute" => MeterKind::TypedCompute, "byte_time" => MeterKind::ByteTime, "net_bytes" => MeterKind::NetBytes,
            _ => return Err(format!("Unknown meter kind '{kind_code}'")),
        };
        if let Err(err) = meter_admits_service(MeterReading { kind, milli_units, quality }) {
            self.unknown_rejected_count = self.unknown_rejected_count.saturating_add(1);
            return Err(format!("Meter rejected ({err:?}): ObservationQuality::Unknown is never zero"));
        }
        if let Some(m) = self.meters.iter_mut().find(|m| m.kind_code == kind_code) {
            m.milli_units = m.milli_units.saturating_add(milli_units);
            m.quality = quality_name(quality).into();
            m.observed = true;
            m.admits_service = true;
        }
        self.refresh_currency_counts();
        Ok(())
    }
}

pub fn load_or_init_commons_snapshot(storage: &Path) -> CommonsAndCurrenciesSnapshot {
    std::fs::read_to_string(commons_snapshot_path(storage)).ok()
        .and_then(|s| serde_json::from_str::<CommonsAndCurrenciesSnapshot>(&s).ok())
        .unwrap_or_else(|| CommonsAndCurrenciesSnapshot::seeded_default(Some(storage)))
}

pub fn save_commons_snapshot(storage: &Path, snap: &CommonsAndCurrenciesSnapshot) -> Result<(), String> {
    let path = commons_snapshot_path(storage);
    if let Some(parent) = path.parent() { std::fs::create_dir_all(parent).map_err(|e| e.to_string())?; }
    std::fs::write(path, serde_json::to_string_pretty(snap).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_root(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("webizen_dir_commons_{tag}_{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn directory_q42_roundtrip_and_turn_1d_gate_enforce_principal_first() {
        let root = test_root("gate");
        assert!(check_os_shell_asset_creation_readiness(&root, None, false).is_err());
        assert!(check_os_shell_asset_creation_readiness(&root, None, true).unwrap().permitted);
        let mut store = load_or_init_sanctuary_directory(&root);
        store.dismiss_all_starter_suggestions();
        assert!(store.active_categories().is_empty());
        store.define_personal_concept(PersonalOntologyConcept {
            concept_iri: "urn:personal:kin-care".into(),
            labels: [("en".into(), "Kin & Care".into()), ("mi".into(), "Whānau".into())].into(),
            broader_iris: vec![], facet_tags: vec!["care".into()], n3_lens_rule: None,
        }).unwrap();
        store.collect_instrument(MountedSemanticInstrument {
            instrument_iri: "si:housing-commons-v1".into(), title: "Housing Commons".into(), version: "1.0".into(),
            collected: true, active: false, concept_iris: vec!["urn:si:housing".into()],
            shacl_shape_iris: vec![], n3_rules: vec![], historical_entry_ids: vec![],
        }).unwrap();
        assert!(store.active_instrument_concepts().is_empty());
        store.activate_instrument("si:housing-commons-v1").unwrap();
        assert_eq!(store.active_instrument_concepts(), vec!["urn:si:housing"]);
        store.set_sanctuary_principal("did:qi:alice", "Alice", true, true);
        store.attest_personal_stewardship_scope(true).unwrap();
        save_sanctuary_directory(&root, &store).unwrap();
        assert!(load_or_init_sanctuary_directory(&root).active_categories().is_empty());
        assert!(check_os_shell_asset_creation_readiness(&root, None, false).unwrap().permitted);
    }

    #[test]
    fn two_party_social_webnet_ceremony_persists_q42_across_two_roots() {
        let (root_a, root_b) = (test_root("peer_a"), test_root("peer_b"));
        let r = complete_two_party_social_webnet_ceremony(
            &root_a, &root_b, "did:qi:alice", "Alice", "did:qi:bob", "Bob",
            ConnectionCeremonyKind::StrangerZeroPriorHistory { discovery_channel: "qr-local".into() },
            StoreAndForwardRelay::HomeHostAppliance, 4242,
        ).unwrap();
        assert!(r.persisted_to_q42 && r.party_a_noisy_or_bps < 10_000 && r.party_b_noisy_or_bps < 10_000);
        assert_eq!(load_or_init_sanctuary_directory(&root_a).connections.len(), 1);
        assert_eq!(load_or_init_sanctuary_directory(&root_b).connections.len(), 1);
    }

    #[test]
    fn commons_tranche_meters_credits_and_six_currencies_enforced() {
        let root = test_root("commons");
        let mut snap = load_or_init_commons_snapshot(&root);
        assert_eq!((snap.ontological_currencies.len(), snap.meters.len()), (6, 5));
        assert!(snap.work_scopes.iter().any(|w| w.scope_kind.is_civics_inquiry()));
        assert!(snap.record_meter_observation("energy_joules", 0, ObservationQuality::Unknown).is_err());
        assert_eq!(snap.unknown_rejected_count, 1);
        let t = &mut snap.foundational_tranches[0];
        assert!(t.record_legal_person_settlement(TrancheLicenseeKind::NaturalPersonPersonalOrHumanitarian, 100).is_err());
        assert_eq!(t.undisbursed_settled_cents(), 2_500_000);
        assert!(!t.is_ready_for_commons_transition());
        let payouts = t.allocate_beneficiary_payouts_cents(1_000).unwrap();
        assert_eq!(payouts[0].1 + payouts[1].1, 1_000);
        let pac = &mut snap.provider_credits[0];
        assert!(pac.draw_cents(99_999).is_err());
        pac.draw_cents(8_000).unwrap();
        assert_eq!(pac.reconcile(UnusedCreditDispositionKind::DelegateToCommonsPool, Some("pool:1".into())).unwrap(), 30_000);
        save_commons_snapshot(&root, &snap).unwrap();
    }
}
