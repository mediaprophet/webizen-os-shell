// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND-4.0

//! Persisted Windows / macOS Guest Shell user preferences & first-run setup state.
//!
//! Stores language, reading comfort (text scale, high contrast), local library path,
//! networking privacy defaults, External & AI Access (MCP) kill switch (default `false`),
//! and a salted SHA3-256 hash of the user's unlock passcode (never plaintext).

use crate::ui_lexicon::normalise_locale;
use serde::{Deserialize, Serialize};
use sha3::{Digest, Sha3_256};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

const GUEST_PREFS_REL_PATH: &str = "guest_preferences.json";

const RECOVERY_WORDLIST: &[&str] = &[
    "harbour", "lantern", "cedar", "river", "compass", "meadow", "quartz", "anchor",
    "willow", "summit", "orchard", "beacon", "pebble", "canyon", "breeze", "forest",
    "silver", "garden", "bridge", "clover", "cobalt", "aurora", "timber", "solstice",
    "granite", "horizon", "cypress", "marigold", "glacier", "sparrow", "terrace", "kestrel",
    "acorn", "blossom", "current", "drift", "ember", "fern", "grove", "haven",
    "island", "jasper", "kelp", "linden", "moss", "nectar", "olive", "prairie",
    "reed", "saffron", "thistle", "umbra", "valley", "wren", "yarrow", "zephyr",
    "alder", "birch", "coral", "delta", "estuary", "fennel", "garnet", "heather",
];

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct GuestPreferences {
    pub locale: String,
    pub ui_scale_percent: u16,
    pub high_contrast: bool,
    pub external_mcp_allowed: bool,
    pub lan_discovery_enabled: bool,
    pub shortcuts_installed: bool,
    pub setup_completed: bool,
    pub local_library_dir: String,
    pub passcode_salt_hex: Option<String>,
    pub passcode_sha3_hex: Option<String>,
    pub recovery_phrase_acknowledged: bool,
}

impl Default for GuestPreferences {
    fn default() -> Self {
        Self {
            locale: "en".to_string(),
            ui_scale_percent: 100,
            high_contrast: false,
            external_mcp_allowed: false,
            lan_discovery_enabled: false,
            shortcuts_installed: false,
            setup_completed: false,
            local_library_dir: String::new(),
            passcode_salt_hex: None,
            passcode_sha3_hex: None,
            recovery_phrase_acknowledged: false,
        }
    }
}

impl GuestPreferences {
    pub fn has_passcode(&self) -> bool {
        self.passcode_sha3_hex
            .as_deref()
            .is_some_and(|h| h.len() == 64)
            && self
                .passcode_salt_hex
                .as_deref()
                .is_some_and(|s| !s.is_empty())
    }

    pub fn set_passcode(&mut self, passcode: &str) -> Result<(), String> {
        let trimmed = passcode.trim();
        if trimmed.chars().count() < 8 {
            return Err("Passcode must be at least 8 characters long.".into());
        }
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let mut salt_hasher = Sha3_256::new();
        salt_hasher.update(b"webizen-passcode-salt-v1:");
        salt_hasher.update(nanos.to_le_bytes());
        salt_hasher.update(std::process::id().to_le_bytes());
        let salt_hex = hex_lower(&salt_hasher.finalize()[..16]);
        let digest_hex = compute_passcode_digest(&salt_hex, trimmed);
        self.passcode_salt_hex = Some(salt_hex);
        self.passcode_sha3_hex = Some(digest_hex);
        Ok(())
    }

    pub fn verify_passcode(&self, candidate: &str) -> bool {
        let (Some(salt), Some(expected)) = (
            self.passcode_salt_hex.as_deref(),
            self.passcode_sha3_hex.as_deref(),
        ) else {
            return false;
        };
        let actual = compute_passcode_digest(salt, candidate.trim());
        constant_time_eq(actual.as_bytes(), expected.as_bytes())
    }
}

fn compute_passcode_digest(salt_hex: &str, passcode: &str) -> String {
    let mut hasher = Sha3_256::new();
    hasher.update(b"webizen-sanctuary-passcode-v1:");
    hasher.update(salt_hex.as_bytes());
    hasher.update(b":");
    hasher.update(passcode.as_bytes());
    hex_lower(&hasher.finalize())
}

fn hex_lower(bytes: &[u8]) -> String {
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write;
        let _ = write!(&mut s, "{b:02x}");
    }
    s
}

fn constant_time_eq(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() {
        return false;
    }
    let mut diff = 0u8;
    for (x, y) in a.iter().zip(b.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

pub fn guest_preferences_path(storage_dir: &Path) -> PathBuf {
    storage_dir.join(GUEST_PREFS_REL_PATH)
}

pub fn load_guest_preferences(storage_dir: &Path) -> GuestPreferences {
    let path = guest_preferences_path(storage_dir);
    let mut prefs = fs::read_to_string(&path)
        .ok()
        .and_then(|raw| serde_json::from_str::<GuestPreferences>(&raw).ok())
        .unwrap_or_default();
    prefs.locale = normalise_locale(&prefs.locale);
    prefs.ui_scale_percent = prefs.ui_scale_percent.clamp(85, 175);
    if prefs.local_library_dir.trim().is_empty() {
        prefs.local_library_dir = storage_dir.join("library").display().to_string();
    }
    prefs
}

pub fn save_guest_preferences(
    storage_dir: &Path,
    prefs: &GuestPreferences,
) -> Result<PathBuf, String> {
    fs::create_dir_all(storage_dir)
        .map_err(|e| format!("create storage dir {}: {e}", storage_dir.display()))?;
    let mut clean = prefs.clone();
    clean.locale = normalise_locale(&clean.locale);
    clean.ui_scale_percent = clean.ui_scale_percent.clamp(85, 175);
    let path = guest_preferences_path(storage_dir);
    let tmp = storage_dir.join(format!("guest_preferences.{}.tmp", std::process::id()));
    let json = serde_json::to_string_pretty(&clean)
        .map_err(|e| format!("serialize guest preferences: {e}"))?;
    fs::write(&tmp, json).map_err(|e| format!("write {}: {e}", tmp.display()))?;
    if path.exists() {
        let _ = fs::remove_file(&path);
    }
    fs::rename(&tmp, &path).map_err(|e| format!("replace {}: {e}", path.display()))?;
    Ok(path)
}

/// Generates 12 human-readable recovery words for paper backup.
pub fn generate_recovery_phrase_words(seed_context: &str) -> [String; 12] {
    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let mut hasher = Sha3_256::new();
    hasher.update(b"webizen-recovery-phrase-v1:");
    hasher.update(seed_context.as_bytes());
    hasher.update(nanos.to_le_bytes());
    hasher.update(std::process::id().to_le_bytes());
    let digest = hasher.finalize();
    std::array::from_fn(|i| {
        let idx = (digest[i] as usize) % RECOVERY_WORDLIST.len();
        RECOVERY_WORDLIST[idx].to_string()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preferences_roundtrip_and_passcode_hashing() {
        let dir = std::env::temp_dir().join(format!("webizen-prefs-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);

        let mut prefs = load_guest_preferences(&dir);
        assert!(!prefs.external_mcp_allowed);
        assert!(!prefs.has_passcode());
        assert!(prefs.set_passcode("short").is_err());

        prefs.locale = "fr".into();
        prefs.ui_scale_percent = 115;
        prefs.high_contrast = true;
        prefs.external_mcp_allowed = false;
        prefs.set_passcode("harbour-lantern-2026").unwrap();
        prefs.recovery_phrase_acknowledged = true;
        prefs.setup_completed = true;
        save_guest_preferences(&dir, &prefs).unwrap();

        let reloaded = load_guest_preferences(&dir);
        assert_eq!(reloaded.locale, "fr");
        assert_eq!(reloaded.ui_scale_percent, 115);
        assert!(reloaded.high_contrast);
        assert!(!reloaded.external_mcp_allowed);
        assert!(reloaded.setup_completed);
        assert!(reloaded.verify_passcode("harbour-lantern-2026"));
        assert!(!reloaded.verify_passcode("wrong-passcode"));

        let words = generate_recovery_phrase_words("test-device");
        assert_eq!(words.len(), 12);
        assert!(words.iter().all(|w| !w.is_empty()));

        let _ = fs::remove_dir_all(&dir);
    }
}
