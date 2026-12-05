// Copyright (c) 2026 Timothy Charles Holborn.
// SPDX-License-Identifier: CC-BY-NC-ND-4.0

//! Ontology-backed multilingual UI lexicon (`assets/ontologies/ui-lexicon.n3`).
//!
//! UI components look up human-readable strings by stable concept IRI
//! (`urn:webizen:ui:...`) and emit `data-concept` + `lang` attributes so
//! languages can be switched dynamically via ontology packs without hardcoding
//! English text into routes or application logic.

use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

pub const EMBEDDED_UI_LEXICON_N3: &str = include_str!("../../../assets/ontologies/ui-lexicon.n3");

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum GuestAppKind {
    Setup,
    Library,
    Browser,
    Poet,
    Sanctuary,
    Talk,
    Mail,
    Wellfair,
    Settings,
}

impl GuestAppKind {
    pub const PRIMARY_SHORTCUTS: &'static [GuestAppKind] = &[
        GuestAppKind::Browser,
        GuestAppKind::Library,
        GuestAppKind::Poet,
        GuestAppKind::Sanctuary,
        GuestAppKind::Setup,
    ];

    pub const ALL: &'static [GuestAppKind] = &[
        GuestAppKind::Setup,
        GuestAppKind::Library,
        GuestAppKind::Browser,
        GuestAppKind::Poet,
        GuestAppKind::Sanctuary,
        GuestAppKind::Talk,
        GuestAppKind::Mail,
        GuestAppKind::Wellfair,
        GuestAppKind::Settings,
    ];

    pub fn parse_slug(raw: &str) -> Option<Self> {
        match raw.trim().to_ascii_lowercase().as_str() {
            "setup" | "welcome" | "onboarding" => Some(Self::Setup),
            "library" | "hypermedia" | "hypermedia-library" => Some(Self::Library),
            "browser" | "web" => Some(Self::Browser),
            "poet" | "studio" | "poet-synth" => Some(Self::Poet),
            "sanctuary" | "vault" | "keep" => Some(Self::Sanctuary),
            "talk" | "chat" => Some(Self::Talk),
            "mail" => Some(Self::Mail),
            "wellfair" | "health" => Some(Self::Wellfair),
            "settings" | "preferences" => Some(Self::Settings),
            _ => None,
        }
    }

    pub fn slug(self) -> &'static str {
        match self {
            Self::Setup => "setup",
            Self::Library => "library",
            Self::Browser => "browser",
            Self::Poet => "poet",
            Self::Sanctuary => "sanctuary",
            Self::Talk => "talk",
            Self::Mail => "mail",
            Self::Wellfair => "wellfair",
            Self::Settings => "settings",
        }
    }

    pub fn concept_iri(self) -> &'static str {
        match self {
            Self::Setup => "urn:webizen:ui:app/setup",
            Self::Library => "urn:webizen:ui:app/library",
            Self::Browser => "urn:webizen:ui:app/browser",
            Self::Poet => "urn:webizen:ui:app/poet",
            Self::Sanctuary => "urn:webizen:ui:app/sanctuary",
            Self::Talk => "urn:webizen:ui:app/talk",
            Self::Mail => "urn:webizen:ui:app/mail",
            Self::Wellfair => "urn:webizen:ui:app/wellfair",
            Self::Settings => "urn:webizen:ui:app/settings",
        }
    }

    pub fn default_window_size(self) -> (f64, f64) {
        match self {
            Self::Setup => (820.0, 560.0),
            Self::Library => (1080.0, 720.0),
            Self::Browser => (1160.0, 780.0),
            Self::Poet => (1160.0, 780.0),
            Self::Sanctuary => (920.0, 680.0),
            Self::Talk => (960.0, 680.0),
            Self::Mail => (1040.0, 720.0),
            Self::Wellfair => (1040.0, 740.0),
            Self::Settings => (920.0, 680.0),
        }
    }

    /// Distinct accent RGB color used when generating per-app `.ico` / `.png` icons.
    pub fn icon_accent_rgb(self) -> (u8, u8, u8) {
        match self {
            Self::Browser => (46, 152, 240),
            Self::Library => (130, 96, 250),
            Self::Poet => (219, 68, 140),
            Self::Sanctuary => (228, 152, 54),
            Self::Setup => (47, 214, 186),
            Self::Talk => (56, 200, 148),
            Self::Mail => (84, 144, 240),
            Self::Wellfair => (232, 92, 118),
            Self::Settings => (132, 162, 184),
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UiConceptEntry {
    pub pref_labels: BTreeMap<String, String>,
    pub definitions: BTreeMap<String, String>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct UiLexicon {
    concepts: BTreeMap<String, UiConceptEntry>,
    locales: BTreeSet<String>,
}

impl UiLexicon {
    pub fn embedded() -> Self {
        let mut lexicon = Self::default();
        lexicon.merge_n3(EMBEDDED_UI_LEXICON_N3);
        lexicon
    }

    pub fn load_with_override_file(path: Option<&Path>) -> Self {
        let mut lexicon = Self::embedded();
        if let Some(p) = path {
            if let Ok(extra) = fs::read_to_string(p) {
                lexicon.merge_n3(&extra);
            }
        }
        lexicon
    }

    pub fn merge_n3(&mut self, n3: &str) {
        let mut current_subject: Option<String> = None;
        for raw_line in n3.lines() {
            let line = raw_line.trim();
            if line.is_empty() || line.starts_with('#') || line.starts_with("@prefix") {
                continue;
            }
            let rest = if let Some(after_open) = line.strip_prefix('<') {
                if let Some(close_idx) = after_open.find('>') {
                    let iri = after_open[..close_idx].trim().to_string();
                    current_subject = Some(iri);
                    after_open[close_idx + 1..].trim()
                } else {
                    continue;
                }
            } else {
                line
            };

            let Some(subject) = current_subject.as_ref() else {
                continue;
            };

            if let Some(tail) = rest.strip_prefix("skos:prefLabel") {
                for (lang, text) in parse_lang_literals(tail) {
                    self.locales.insert(lang.clone());
                    self.concepts
                        .entry(subject.clone())
                        .or_default()
                        .pref_labels
                        .insert(lang, text);
                }
            } else if let Some(tail) = rest.strip_prefix("skos:definition") {
                for (lang, text) in parse_lang_literals(tail) {
                    self.locales.insert(lang.clone());
                    self.concepts
                        .entry(subject.clone())
                        .or_default()
                        .definitions
                        .insert(lang, text);
                }
            }

            if line.ends_with('.') {
                current_subject = None;
            }
        }
    }

    pub fn label<'a>(&'a self, concept_iri: &'a str, locale: &str) -> &'a str {
        let norm = normalise_locale(locale);
        if let Some(entry) = self.concepts.get(concept_iri) {
            if let Some(v) = entry.pref_labels.get(&norm) {
                return v.as_str();
            }
            if let Some((base, _)) = norm.split_once('-') {
                if let Some(v) = entry.pref_labels.get(base) {
                    return v.as_str();
                }
            }
            if let Some(v) = entry.pref_labels.get("en") {
                return v.as_str();
            }
        }
        concept_iri
    }

    pub fn definition(&self, concept_iri: &str, locale: &str) -> Option<&str> {
        let norm = normalise_locale(locale);
        let entry = self.concepts.get(concept_iri)?;
        if let Some(v) = entry.definitions.get(&norm) {
            return Some(v.as_str());
        }
        if let Some((base, _)) = norm.split_once('-') {
            if let Some(v) = entry.definitions.get(base) {
                return Some(v.as_str());
            }
        }
        entry.definitions.get("en").map(|s| s.as_str())
    }

    pub fn supported_locales(&self) -> Vec<String> {
        self.locales.iter().cloned().collect()
    }
}

pub fn normalise_locale(raw: &str) -> String {
    let cleaned = raw.trim().replace('_', "-").to_ascii_lowercase();
    if cleaned.is_empty() {
        "en".to_string()
    } else {
        cleaned
    }
}

fn parse_lang_literals(input: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let bytes = input.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            i += 1;
            let mut text = String::new();
            while i < bytes.len() {
                if bytes[i] == b'\\' && i + 1 < bytes.len() {
                    text.push(bytes[i + 1] as char);
                    i += 2;
                } else if bytes[i] == b'"' {
                    i += 1;
                    break;
                } else {
                    // Decode UTF-8 char cleanly.
                    let ch = input[i..].chars().next().unwrap();
                    text.push(ch);
                    i += ch.len_utf8();
                }
            }
            let mut lang = "en".to_string();
            if i < bytes.len() && bytes[i] == b'@' {
                i += 1;
                let start = i;
                while i < bytes.len()
                    && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'-')
                {
                    i += 1;
                }
                if i > start {
                    lang = input[start..i].to_ascii_lowercase();
                }
            }
            out.push((lang, text));
        } else {
            i += 1;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn embedded_lexicon_resolves_multilingual_labels_and_english_fallback() {
        let lex = UiLexicon::embedded();
        assert_eq!(lex.label("urn:webizen:ui:app/browser", "en"), "Webizen Browser");
        assert_eq!(lex.label("urn:webizen:ui:app/browser", "es"), "Navegador Webizen");
        assert_eq!(lex.label("urn:webizen:ui:app/browser", "fr-CA"), "Navigateur Webizen");
        assert_eq!(lex.label("urn:webizen:ui:app/browser", "ja"), "Webizen ブラウザ");
        assert_eq!(lex.label("urn:webizen:ui:app/sanctuary", "en"), "Sanctuary");
        assert_eq!(
            lex.label("urn:webizen:ui:privacy/externalAccess", "de"),
            "External apps & AI access (MCP)"
        );
        assert!(lex
            .definition("urn:webizen:ui:privacy/externalAccess", "en")
            .unwrap()
            .contains("no external apps"));
    }

    #[test]
    fn guest_app_slugs_resolve_cleanly() {
        assert_eq!(GuestAppKind::parse_slug("browser"), Some(GuestAppKind::Browser));
        assert_eq!(GuestAppKind::parse_slug("library"), Some(GuestAppKind::Library));
        assert_eq!(GuestAppKind::parse_slug("poet"), Some(GuestAppKind::Poet));
        assert_eq!(GuestAppKind::parse_slug("sanctuary"), Some(GuestAppKind::Sanctuary));
        assert_eq!(GuestAppKind::parse_slug("setup"), Some(GuestAppKind::Setup));
    }
}
