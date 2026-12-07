// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND-4.0

//! Directory-gated 432-morphism Synth discovery, "My Agents" `.qar` provenance,
//! and native `webizen.au` QualiaPortal surface routing (`WP-NP-08`).

use crate::browser_app::BrowserExecutionMode;
use crate::host_stewardship::validate_human_centric_host_nomenclature;
use crate::native_gpu::{is_apple_silicon_adapter, NativeEtalonStatus};
use crate::poet_synth::{
    HYPERMEDIA_CATEGORY_COUNT, HYPERMEDIA_MORPHISM_COUNT, HYPERMEDIA_ONTOLOGY_NQUINS,
};
use serde::{Deserialize, Serialize};
use std::fs;
use std::net::{SocketAddr, TcpStream};
use std::path::Path;
use std::time::Duration;
use vibescript_abi::NQuin48;

pub const SYNTH_STANDALONE_DEFAULT_PORT: u16 = 8787;
pub const DIRECTORY_STORE_REL_PATH: &str = "directory/sanctuary_directory.q42";
pub const DIRECTORY_ONBOARDING_PROMPT: &str =
    "Establish your Sanctuary Principal and at least one Social/Relational Directory connection or scope in Directory before creating user assets";
pub const SYNTH_COPYRIGHT_NOTICE: &str = "Copyright (c) 2026 Timothy Charles Holborn · CC-BY-NC-ND-4.0";
pub const FIVE_ORTHOGONAL_METERS: [&str; 5] =
    ["EnergyJoules", "TimeSeconds", "TypedCompute", "ByteTime", "NetBytes"];

fn five_meters_owned() -> [String; 5] {
    FIVE_ORTHOGONAL_METERS.map(String::from)
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct SynthServiceStatus {
    pub standalone_running: bool,
    pub endpoint_url: String,
    pub port: u16,
    pub in_process_morphisms: usize,
    pub categories: usize,
    pub ontology_nquins: usize,
    pub license_notice: String,
    pub mode_summary: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum AssetLicensingRegime {
    SelfExtinguishingCommonsProfile,
    OngoingCommercialRoyaltyProfile,
}

impl AssetLicensingRegime {
    pub const fn iri(self) -> &'static str {
        match self {
            Self::SelfExtinguishingCommonsProfile => {
                "https://ns.webcivics.net/commons#SelfExtinguishingCommonsProfile"
            }
            Self::OngoingCommercialRoyaltyProfile => {
                "https://ns.webcivics.net/commons#OngoingCommercialRoyaltyProfile"
            }
        }
    }

    pub const fn label(self) -> &'static str {
        match self {
            Self::SelfExtinguishingCommonsProfile => "Regime A · SelfExtinguishingCommonsProfile",
            Self::OngoingCommercialRoyaltyProfile => "Regime B · OngoingCommercialRoyaltyProfile",
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectoryReadyInput {
    pub principal_did: String,
    pub directory_scope_id: String,
    pub relation_ref: String,
    pub is_ephemeral_scratch: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MyAgentsAttributionRequest {
    pub asset_slug: String,
    pub artifact_kind: String,
    pub agent_instrument_ref: String,
    pub employed_construct_cost_minor_units: i64,
    pub exploratory_construct_cost_minor_units: i64,
    pub licensing_regime: AssetLicensingRegime,
    pub qdnf_daemon_port: u16,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DirectoryGatedAssetReceipt {
    pub allowed: bool,
    pub ephemeral_scratch: bool,
    pub onboarding_prompt: Option<String>,
    pub principal_did: String,
    pub directory_scope_id: String,
    pub relation_ref: String,
    pub directory_file_present: bool,
    pub acts_for_predicate: String,
    pub vendor_authorship_claimed: bool,
    pub agent_instrument_ref: String,
    pub employed_construct_cost_minor_units: i64,
    pub exploratory_construct_cost_minor_units: i64,
    pub total_construct_cost_minor_units: i64,
    pub licensing_regime_iri: String,
    pub qdnf_meter_endpoint: String,
    pub metered_dimensions: [String; 5],
    pub sealed_nquin_parity: u64,
    pub summary: String,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct WebizenAuNativeSurfaceDescriptor {
    pub is_webizen_ecosystem_origin: bool,
    pub canonical_origin: String,
    pub surface_kind: String,
    pub execution_mode: BrowserExecutionMode,
    pub renderer_backend: String,
    pub cuda_compute_lane_available: bool,
    pub wasm_fallback_active: bool,
    pub qdnf_daemon_url: String,
    pub five_meters: [String; 5],
    pub anvil_workgroup_size: u16,
    pub summary: String,
}

/// Probe whether standalone Webizen AI Synth (`127.0.0.1:8787+`) is running alongside
/// the in-process 432-morphism workbench without swallowing standalone Synth.
pub fn discover_synth_service_status(preferred_port: Option<u16>) -> SynthServiceStatus {
    let base = preferred_port.unwrap_or(SYNTH_STANDALONE_DEFAULT_PORT);
    let ports = [base, base.saturating_add(1), base.saturating_add(2)];
    let found_port = ports.into_iter().find(|&port| {
        let addr: SocketAddr = ([127, 0, 0, 1], port).into();
        TcpStream::connect_timeout(&addr, Duration::from_millis(45)).is_ok()
    });
    let active_port = found_port.unwrap_or(base);
    let standalone_running = found_port.is_some();
    let mode_summary = if standalone_running {
        format!(
            "Standalone Synth active on :{active_port} alongside in-process {HYPERMEDIA_MORPHISM_COUNT}-morphism workbench ({HYPERMEDIA_CATEGORY_COUNT} categories · {HYPERMEDIA_ONTOLOGY_NQUINS} NQuin48 facts)"
        )
    } else {
        format!(
            "In-process {HYPERMEDIA_MORPHISM_COUNT}-morphism workbench active ({HYPERMEDIA_CATEGORY_COUNT} categories · {HYPERMEDIA_ONTOLOGY_NQUINS} NQuin48 facts); standalone Synth :{base}+ optional"
        )
    };
    SynthServiceStatus {
        standalone_running,
        endpoint_url: format!("http://127.0.0.1:{active_port}"),
        port: active_port,
        in_process_morphisms: HYPERMEDIA_MORPHISM_COUNT,
        categories: HYPERMEDIA_CATEGORY_COUNT,
        ontology_nquins: HYPERMEDIA_ONTOLOGY_NQUINS,
        license_notice: SYNTH_COPYRIGHT_NOTICE.into(),
        mode_summary,
    }
}

/// Turn 1D Directory-First Gate: verifies `{storage}/directory/sanctuary_directory.q42` or
/// `DirectoryReadyInput` before non-scratch `.vibe`/`.10d`/`.hmc` creation, then binds
/// `"My Agents"` non-vendor provenance (`values:actsFor`), `.qar` employed + exploratory
/// integer construct costs, Regime A/B licensing, and `:4242` 5-meter attribution.
pub fn evaluate_and_seal_directory_gated_asset(
    storage: &Path,
    directory_input: &DirectoryReadyInput,
    asset_req: &MyAgentsAttributionRequest,
) -> DirectoryGatedAssetReceipt {
    let q42_path = storage.join(DIRECTORY_STORE_REL_PATH);
    let mut directory_file_present = q42_path.is_file();
    let mut principal_did = directory_input.principal_did.trim().to_string();
    let mut scope_id = directory_input.directory_scope_id.trim().to_string();
    let mut relation_ref = directory_input.relation_ref.trim().to_string();
    if let Ok(q42_store) = qualia_client_core::directory::UserOrganisedDirectoryStore::load_q42(&q42_path) {
        directory_file_present = true;
        if let Some(p) = &q42_store.sanctuary_principal {
            if principal_did.is_empty() && p.active && p.is_natural_person {
                principal_did = p.principal_did.clone();
            }
        }
        if qualia_client_core::directory::DirectoryAssetReadinessGate::evaluate(
            &q42_store,
            (!scope_id.is_empty()).then_some(scope_id.as_str()),
            directory_input.is_ephemeral_scratch,
        )
        .is_ok()
        {
            if scope_id.is_empty() {
                scope_id = "directory:sanctuary_directory.q42".to_string();
            }
            if relation_ref.is_empty() {
                relation_ref = q42_store
                    .connections
                    .first()
                    .map(|c| c.connection_id.clone())
                    .unwrap_or_else(|| "spc:personalStewardshipScope".to_string());
            }
        }
    } else if let Ok(raw) = fs::read_to_string(&q42_path) {
        directory_file_present = !raw.trim().is_empty();
        for token in raw.split_whitespace() {
            if principal_did.is_empty() && token.starts_with("did:") {
                principal_did = token.trim_matches(|c: char| !c.is_ascii_alphanumeric() && c != ':' && c != '-' && c != '_').to_string();
            } else if relation_ref.is_empty() && (token.contains("spc:") || token.contains("dir:") || token.contains("guardianship:")) {
                relation_ref = token.to_string();
            }
        }
        if scope_id.is_empty() && directory_file_present {
            scope_id = "directory:sanctuary_directory.q42".to_string();
        }
    }

    let port = if asset_req.qdnf_daemon_port == 0 { 4242 } else { asset_req.qdnf_daemon_port };
    let meter_url = format!("http://127.0.0.1:{port}");
    for field in [
        principal_did.as_str(),
        scope_id.as_str(),
        relation_ref.as_str(),
        asset_req.asset_slug.as_str(),
        asset_req.agent_instrument_ref.as_str(),
    ] {
        if let Err(err) = validate_human_centric_host_nomenclature(field) {
            return make_rejected_receipt(directory_input.is_ephemeral_scratch, directory_file_present, asset_req, meter_url, err);
        }
    }

    if !directory_input.is_ephemeral_scratch && (principal_did.is_empty() || (scope_id.is_empty() && relation_ref.is_empty())) {
        return make_rejected_receipt(false, directory_file_present, asset_req, meter_url, DIRECTORY_ONBOARDING_PROMPT.into());
    }

    let employed = asset_req.employed_construct_cost_minor_units.max(0);
    let exploratory = asset_req.exploratory_construct_cost_minor_units.max(0);
    let total = employed.saturating_add(exploratory);
    let subject = format!(
        "qualia://assets/{}/{}",
        asset_req.artifact_kind.trim().trim_start_matches('.'),
        asset_req.asset_slug.trim()
    );
    let quin = NQuin48::invariant(&subject, "https://ns.webcivics.net/values#actsFor", total as u64);
    debug_assert!(quin.verify_parity());
    let agent_ref = if asset_req.agent_instrument_ref.trim().is_empty() {
        "agent:software:local-instrument".to_string()
    } else {
        asset_req.agent_instrument_ref.trim().to_string()
    };
    let summary = if directory_input.is_ephemeral_scratch {
        format!("Ephemeral scratch allowed ({}) · not sealed as persistent Directory asset", asset_req.asset_slug)
    } else {
        format!(
            "Directory-gated seal OK · Principal={principal_did} · My Agents={agent_ref} (values:actsFor, 0 vendor authorship) · .qar cost={total} minor units ({employed} employed + {exploratory} exploratory) · {} · NQuin48 {:#018x}",
            asset_req.licensing_regime.label(),
            quin.parity()
        )
    };

    DirectoryGatedAssetReceipt {
        allowed: true,
        ephemeral_scratch: directory_input.is_ephemeral_scratch,
        onboarding_prompt: None,
        principal_did,
        directory_scope_id: scope_id,
        relation_ref,
        directory_file_present,
        acts_for_predicate: "values:actsFor".into(),
        vendor_authorship_claimed: false,
        agent_instrument_ref: agent_ref,
        employed_construct_cost_minor_units: employed,
        exploratory_construct_cost_minor_units: exploratory,
        total_construct_cost_minor_units: total,
        licensing_regime_iri: asset_req.licensing_regime.iri().into(),
        qdnf_meter_endpoint: meter_url,
        metered_dimensions: five_meters_owned(),
        sealed_nquin_parity: quin.parity(),
        summary,
    }
}

fn make_rejected_receipt(
    ephemeral_scratch: bool,
    directory_file_present: bool,
    asset_req: &MyAgentsAttributionRequest,
    qdnf_meter_endpoint: String,
    prompt: String,
) -> DirectoryGatedAssetReceipt {
    DirectoryGatedAssetReceipt {
        allowed: false, ephemeral_scratch, onboarding_prompt: Some(prompt.clone()),
        principal_did: String::new(), directory_scope_id: String::new(), relation_ref: String::new(),
        directory_file_present, acts_for_predicate: "values:actsFor".into(),
        vendor_authorship_claimed: false, agent_instrument_ref: asset_req.agent_instrument_ref.clone(),
        employed_construct_cost_minor_units: 0, exploratory_construct_cost_minor_units: 0,
        total_construct_cost_minor_units: 0, licensing_regime_iri: asset_req.licensing_regime.iri().into(),
        qdnf_meter_endpoint, metered_dimensions: five_meters_owned(),
        sealed_nquin_parity: 0, summary: prompt,
    }
}

/// Resolve `https://webizen.au` (and `poet.webizen.au`, `galaxy.webizen.au`, `dev.civics.au`)
/// to native `QualiaPortal` + Anvil-selected fastest hardware backend (`Vulkan` / `CUDA` /
/// `Metal` / `DX12`), falling back to WASM **only** when `local_runtime_present == false`.
pub fn resolve_webizen_au_native_surface(
    uri: &str,
    gpu: &NativeEtalonStatus,
    local_runtime_present: bool,
    daemon_port: u16,
) -> WebizenAuNativeSurfaceDescriptor {
    let norm = uri.trim().to_ascii_lowercase();
    let port = if daemon_port == 0 { 4242 } else { daemon_port };
    let (is_eco, canonical_origin, surface_kind) = if norm.contains("galaxy.webizen.au") {
        (true, "https://galaxy.webizen.au", "Thoughtware Galaxy 10D Ontology Studio")
    } else if norm.contains("poet.webizen.au") {
        (true, "https://poet.webizen.au", "Poet Native Online Studio")
    } else if norm.contains("dev.civics.au") {
        (true, "https://dev.civics.au", "Civics Commons Spatial Surface")
    } else if norm.contains("webizen.au") || norm.starts_with("qualia://") || norm.starts_with("webizen://") {
        (true, "https://webizen.au", "QualiaPortal World Host")
    } else {
        (false, uri.trim(), "External Web Origin")
    };

    let wasm_fallback_active = !local_runtime_present;
    let renderer_backend = if wasm_fallback_active {
        "WASM + WebGPU/WebGL2 (No-Local-Runtime Fallback)".to_string()
    } else if let Some(adapter) = &gpu.primary_adapter {
        if is_apple_silicon_adapter(adapter) && adapter.backend == "Metal" {
            "Metal (Unified Memory · QualiaPortal)".to_string()
        } else if gpu.cuda_compute_lane_available {
            format!("{} + CUDA Compute Lane (QualiaPortal)", adapter.backend)
        } else {
            format!("{} (Anvil Native · QualiaPortal)", adapter.backend)
        }
    } else if gpu.cuda_compute_lane_available {
        "Vulkan + CUDA Compute Lane (QualiaPortal)".to_string()
    } else {
        "Etalon Native Fallback (QualiaPortal)".to_string()
    };

    let execution_mode = match (is_eco, local_runtime_present) {
        (true, true) => BrowserExecutionMode::QualiaNative,
        (true, false) => BrowserExecutionMode::HybridAugmented,
        (false, _) => BrowserExecutionMode::TraditionalWeb,
    };
    let summary = if wasm_fallback_active {
        format!("{surface_kind} ({canonical_origin}) -> WASM fallback active because local :{port} runtime is offline")
    } else {
        format!("{surface_kind} ({canonical_origin}) -> {renderer_backend} · WASM bypassed · QDNF :{port} + 5 meters")
    };

    WebizenAuNativeSurfaceDescriptor {
        is_webizen_ecosystem_origin: is_eco,
        canonical_origin: canonical_origin.to_string(),
        surface_kind: surface_kind.to_string(),
        execution_mode,
        renderer_backend,
        cuda_compute_lane_available: gpu.cuda_compute_lane_available,
        wasm_fallback_active,
        qdnf_daemon_url: format!("http://127.0.0.1:{port}"),
        five_meters: five_meters_owned(),
        anvil_workgroup_size: gpu.specializer_hints.workgroup_size,
        summary,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::native_gpu::NativeGpuAdapterInfo;

    fn mock_gpu(vendor_id: u16, backend: &str, name: &str, cuda: bool) -> NativeEtalonStatus {
        NativeEtalonStatus {
            native_gpu_active: true,
            primary_adapter: Some(NativeGpuAdapterInfo {
                name: name.into(), vendor_id, device_id: 0x2531,
                backend: backend.into(), device_type: "DiscreteGpu".into(),
                driver: backend.into(), driver_info: "1.0".into(),
            }),
            adapters: Vec::new(),
            anvil_profile: anvil_core::NodeProfile64::empty(),
            specializer_hints: anvil_gpu::hints_for_pci(vendor_id, 0x2531),
            native_vibe_provider_count: 11,
            nquin_parity_verified: true,
            may_advertise_hardware_attested_vault: false,
            cuda_compute_lane_available: cuda,
            wasm_bypassed: true,
            summary_label: "test".into(),
        }
    }

    #[test]
    fn synth_discovery_reports_1186_morphisms_and_cc_by_nc_nd_notice() {
        let status = discover_synth_service_status(Some(59_877));
        assert_eq!(status.in_process_morphisms, 1_186);
        assert_eq!(status.categories, 84);
        assert_eq!(status.ontology_nquins, 3_558);
        assert!(status.license_notice.contains("CC-BY-NC-ND-4.0"));
    }

    #[test]
    fn turn_1d_directory_gate_fails_closed_then_seals_my_agents_and_qar_costs() {
        let tmp = std::env::temp_dir().join(format!("wz-dir-gate-{}", std::process::id()));
        let _ = fs::remove_dir_all(&tmp);
        let req = MyAgentsAttributionRequest {
            asset_slug: "eucalypt-canopy-10d".into(),
            artifact_kind: "10d".into(),
            agent_instrument_ref: "agent:software:codex-local".into(),
            employed_construct_cost_minor_units: 1_250,
            exploratory_construct_cost_minor_units: 450,
            licensing_regime: AssetLicensingRegime::SelfExtinguishingCommonsProfile,
            qdnf_daemon_port: 4242,
        };
        let empty = DirectoryReadyInput::default();
        let denied = evaluate_and_seal_directory_gated_asset(&tmp, &empty, &req);
        assert!(!denied.allowed);
        assert_eq!(denied.onboarding_prompt.as_deref(), Some(DIRECTORY_ONBOARDING_PROMPT));

        let scratch = DirectoryReadyInput { is_ephemeral_scratch: true, ..Default::default() };
        assert!(evaluate_and_seal_directory_gated_asset(&tmp, &scratch, &req).allowed);

        let mut q42_store = qualia_client_core::directory::UserOrganisedDirectoryStore::new(1);
        q42_store.save_q42(&tmp.join(DIRECTORY_STORE_REL_PATH)).unwrap();
        assert!(!evaluate_and_seal_directory_gated_asset(&tmp, &empty, &req).allowed);
        q42_store.set_sanctuary_principal("did:qi:alice", "Alice", true, true);
        q42_store.attest_personal_stewardship_scope(true).unwrap();
        q42_store.save_q42(&tmp.join(DIRECTORY_STORE_REL_PATH)).unwrap();
        let sealed = evaluate_and_seal_directory_gated_asset(&tmp, &empty, &req);
        assert!(sealed.allowed && sealed.directory_file_present);
        assert_eq!(sealed.principal_did, "did:qi:alice");
        assert_eq!(sealed.acts_for_predicate, "values:actsFor");
        assert!(!sealed.vendor_authorship_claimed);
        assert_eq!(sealed.total_construct_cost_minor_units, 1_700);
        assert_ne!(sealed.sealed_nquin_parity, 0);
        let _ = fs::remove_dir_all(&tmp);
    }

    #[test]
    fn webizen_au_resolves_native_accelerators_and_only_falls_back_when_runtime_absent() {
        let nv = mock_gpu(0x10DE, "Vulkan", "NVIDIA RTX 4070", true);
        for url in [
            "https://webizen.au",
            "https://poet.webizen.au",
            "https://galaxy.webizen.au",
            "https://dev.civics.au",
        ] {
            let native = resolve_webizen_au_native_surface(url, &nv, true, 4242);
            assert!(native.is_webizen_ecosystem_origin && !native.wasm_fallback_active);
            assert_eq!(native.execution_mode, BrowserExecutionMode::QualiaNative);
            assert!(native.renderer_backend.contains("CUDA Compute Lane"));
            assert_eq!(native.five_meters, five_meters_owned());
            let fallback = resolve_webizen_au_native_surface(url, &nv, false, 4242);
            assert!(fallback.wasm_fallback_active && fallback.renderer_backend.contains("WASM"));
        }
        let apple = mock_gpu(0x106B, "Metal", "Apple M3 Max", false);
        assert!(resolve_webizen_au_native_surface("https://webizen.au", &apple, true, 4242)
            .renderer_backend
            .contains("Metal"));
    }
}
