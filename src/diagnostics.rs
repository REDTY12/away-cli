use clap::ValueEnum;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Severity {
    Info,
    Warning,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Target {
    Linux,
    Windows,
    Macos,
}

impl Target {
    pub const ALL: [Self; 3] = [Self::Linux, Self::Windows, Self::Macos];
}

#[derive(Debug, Serialize)]
pub struct Finding {
    pub rule_id: String,
    pub severity: Severity,
    pub confidence: String,
    pub path: String,
    pub line: usize,
    pub column: usize,
    pub end_line: usize,
    pub end_column: usize,
    pub title: String,
    pub description: String,
    pub evidence: String,
    pub remediation: String,
    pub targets: Vec<Target>,
}

#[derive(Debug, Default, Serialize)]
pub struct Report {
    pub schema_version: String,
    pub findings: Vec<Finding>,
    pub files_scanned: usize,
    pub skipped: std::collections::BTreeMap<String, usize>,
    pub incomplete: bool,
    pub errors: Vec<String>,
}

pub fn safe(text: &str) -> String {
    text.chars()
        .flat_map(|c| {
            if c.is_control() {
                c.escape_default().collect::<Vec<_>>()
            } else {
                vec![c]
            }
        })
        .collect()
}
