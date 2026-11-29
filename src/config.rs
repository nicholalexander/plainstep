//! Configuration (`.plainstep.toml`). Discovery/merging with CLI flags lives in `discover`.

use crate::diagnostic::Severity;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};

pub const CONFIG_FILE_NAME: &str = ".plainstep.toml";

/// How sentence length limits are chosen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mode {
    /// Per-sentence detection: imperative => procedural (20), else descriptive (25).
    #[default]
    Auto,
    Procedural,
    Descriptive,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Spelling {
    #[default]
    Us,
    Off,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct Limits {
    pub procedural: u32,
    pub descriptive: u32,
    pub paragraph_sentences: u32,
    pub noun_cluster: u32,
}

impl Default for Limits {
    fn default() -> Self {
        Limits { procedural: 20, descriptive: 25, paragraph_sentences: 6, noun_cluster: 3 }
    }
}

#[derive(Clone, Debug, Default, Deserialize)]
#[serde(default)]
pub struct RuleConfig {
    pub enabled: Option<bool>,
    pub severity: Option<Severity>,
    /// STE-1.1 only: severity for words that are in neither the dictionary nor the term list.
    pub unknown_severity: Option<Severity>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(default)]
pub struct Config {
    pub mode: Mode,
    /// Term-list files (TN/TV), relative to the config file's directory.
    pub terms: Vec<PathBuf>,
    pub spelling: Spelling,
    /// Signal words accepted for safety instructions (rule 7.1).
    pub safety_labels: Vec<String>,
    /// Labels that introduce notes (rule 5.5).
    pub note_labels: Vec<String>,
    pub limits: Limits,
    /// Per-rule overrides keyed by rule ID, e.g. `[rules."STE-2.1"]`.
    pub rules: HashMap<String, RuleConfig>,
    /// Report ALL-CAPS acronyms and mid-sentence proper nouns as unknown words.
    pub strict: bool,
    /// Directory the config was loaded from (term paths resolve against it).
    #[serde(skip)]
    pub base_dir: Option<PathBuf>,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            mode: Mode::Auto,
            terms: Vec::new(),
            spelling: Spelling::Us,
            safety_labels: vec!["WARNING".into(), "CAUTION".into()],
            note_labels: vec!["NOTE".into()],
            limits: Limits::default(),
            rules: HashMap::new(),
            strict: false,
            base_dir: None,
        }
    }
}

impl Config {
    /// Parse TOML. Rule IDs in `[rules."…"]` are normalised ("8.1", "ste-8.1" -> "STE-8.1").
    pub fn from_toml_str(s: &str) -> Result<Config, String> {
        let mut cfg: Config = toml::from_str(s).map_err(|e| e.to_string())?;
        cfg.rules = cfg.rules.into_iter().map(|(k, v)| (crate::rules::normalize_id(&k), v)).collect();
        Ok(cfg)
    }

    pub fn load(path: &Path) -> Result<Config, String> {
        let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
        let mut cfg = Config::from_toml_str(&text).map_err(|e| format!("{}: {e}", path.display()))?;
        cfg.base_dir = path.parent().map(Path::to_path_buf);
        Ok(cfg)
    }

    pub fn rule(&self, id: &str) -> Option<&RuleConfig> {
        self.rules.get(id)
    }

    pub fn rule_enabled(&self, id: &str) -> bool {
        self.rule(id).and_then(|r| r.enabled).unwrap_or(true)
    }

    /// Enable or disable a rule, keeping any other per-rule settings (e.g. its severity).
    pub fn set_rule_enabled(&mut self, id: &str, enabled: bool) {
        self.rules.entry(id.to_string()).or_default().enabled = Some(enabled);
    }

    /// Rule IDs configured under `[rules]` that are not in the catalog (likely typos).
    pub fn unknown_rule_ids(&self) -> Vec<&str> {
        let mut v: Vec<&str> =
            self.rules.keys().map(String::as_str).filter(|id| crate::rules::find(id).is_none()).collect();
        v.sort_unstable();
        v
    }

    /// Resolved term-list paths.
    pub fn term_paths(&self) -> Vec<PathBuf> {
        self.terms
            .iter()
            .map(|p| match (&self.base_dir, p.is_absolute()) {
                (Some(base), false) => base.join(p),
                _ => p.clone(),
            })
            .collect()
    }
}

/// Walk up from `start` looking for `.plainstep.toml`.
pub fn discover(start: &Path) -> Option<PathBuf> {
    let mut dir = Some(start);
    while let Some(d) = dir {
        let candidate = d.join(CONFIG_FILE_NAME);
        if candidate.is_file() {
            return Some(candidate);
        }
        dir = d.parent();
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_full_config() {
        let cfg = Config::from_toml_str(
            r#"
mode = "procedural"
terms = ["ste-terms.txt"]
spelling = "off"
[limits]
paragraph_sentences = 4
[rules."8.1"]
severity = "warning"
[rules.gr6]
enabled = false
"#,
        )
        .unwrap();
        assert_eq!(cfg.mode, Mode::Procedural);
        assert_eq!(cfg.spelling, Spelling::Off);
        assert_eq!(cfg.limits.paragraph_sentences, 4);
        assert_eq!(cfg.limits.procedural, 20);
        assert_eq!(cfg.rule("STE-8.1").and_then(|r| r.severity), Some(Severity::Warning));
        assert!(!cfg.rule_enabled("GR-6"));
        assert!(cfg.rule_enabled("GR-7"));
        assert!(cfg.unknown_rule_ids().is_empty());
    }

    #[test]
    fn set_enabled_keeps_severity() {
        let mut cfg = Config::from_toml_str("[rules.\"STE-8.1\"]\nseverity = \"info\"\n").unwrap();
        cfg.set_rule_enabled("STE-8.1", false);
        assert!(!cfg.rule_enabled("STE-8.1"));
        assert_eq!(cfg.rule("STE-8.1").and_then(|r| r.severity), Some(Severity::Info));
    }

    #[test]
    fn unknown_ids_and_bad_toml() {
        let cfg = Config::from_toml_str("[rules.\"STE-99.9\"]\nenabled = false\n").unwrap();
        assert_eq!(cfg.unknown_rule_ids(), vec!["STE-99.9"]);
        assert!(Config::from_toml_str("mode = \"fast\"").is_err());
    }

    #[test]
    fn term_paths_resolve_against_config_dir() {
        let mut cfg = Config::from_toml_str("terms = [\"t.txt\", \"/abs/u.txt\"]").unwrap();
        cfg.base_dir = Some(PathBuf::from("/proj"));
        assert_eq!(cfg.term_paths(), vec![PathBuf::from("/proj/t.txt"), PathBuf::from("/abs/u.txt")]);
    }
}
