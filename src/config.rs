use crate::diagnostics::{Severity, Target};
use serde::Deserialize;
use std::{collections::BTreeMap, path::Path};

#[derive(Debug, Default, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub scan: Scan,
    pub rules: BTreeMap<String, String>,
    pub suppress: Vec<Suppression>,
}

#[derive(Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Scan {
    pub targets: Vec<Target>,
    pub exclude: Vec<String>,
    pub max_file_size: u64,
    pub default_excludes: bool,
}
impl Default for Scan {
    fn default() -> Self {
        Self {
            targets: Target::ALL.to_vec(),
            exclude: vec![],
            max_file_size: 1_048_576,
            default_excludes: true,
        }
    }
}
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Suppression {
    pub rule: String,
    pub path: String,
}
impl Config {
    pub fn load(root: &Path) -> Result<Self, Box<dyn std::error::Error>> {
        let path = root.join("untether.toml");
        let config: Self = match crate::filesystem::read_text(&path, 1_048_576) {
            Ok(text) => toml::from_str(&text).map_err(|e| {
                let position = e.span().map_or(String::new(), |span| {
                    let prefix = text.get(..span.start).unwrap_or("");
                    let line = prefix.bytes().filter(|b| *b == b'\n').count() + 1;
                    format!(" near line {line}")
                });
                format!(
                    "invalid untether.toml{position}: unknown key, invalid value or malformed TOML; see examples/untether.toml"
                )
            })?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Self::default(),
            Err(e) => return Err(e.into()),
        };
        config.validate()?;
        Ok(config)
    }
    pub fn validate(&self) -> Result<(), Box<dyn std::error::Error>> {
        if self.scan.targets.is_empty() || self.scan.max_file_size == 0 {
            return Err("targets and max_file_size must be nonempty/positive".into());
        }
        for (id, level) in &self.rules {
            if !crate::scanner::RULES.iter().any(|r| r.id == id) {
                return Err(format!("unknown rule {id}").into());
            }
            if !["off", "info", "warning", "error"].contains(&level.as_str()) {
                return Err(format!(
                    "invalid severity for {id}; expected off, info, warning or error"
                )
                .into());
            }
        }
        for s in &self.suppress {
            if !crate::scanner::RULES.iter().any(|r| r.id == s.rule) {
                return Err(format!("unknown rule {}", s.rule).into());
            }
            globset::Glob::new(&s.path)?;
        }
        for pattern in &self.scan.exclude {
            globset::Glob::new(pattern)?;
        }
        Ok(())
    }
    pub fn severity(&self, id: &str, default: Severity) -> Option<Severity> {
        match self.rules.get(id).map(String::as_str) {
            Some("off") => None,
            Some("info") => Some(Severity::Info),
            Some("warning") => Some(Severity::Warning),
            Some("error") => Some(Severity::Error),
            _ => Some(default),
        }
    }
}
