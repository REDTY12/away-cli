use crate::{
    config::Config,
    diagnostics::{Finding, Report, Severity, Target},
    rules,
};
use globset::Glob;
use std::{
    collections::BTreeMap,
    fs,
    io::Read,
    path::{Path, PathBuf},
};

pub struct Rule {
    pub id: &'static str,
    pub title: &'static str,
    pub description: &'static str,
    pub remediation: &'static str,
    pub severity: Severity,
    pub confidence: &'static str,
    pub targets: &'static [Target],
    pub support: &'static str,
    pub limitations: &'static str,
}

pub const RULES: &[Rule] = &[
    Rule {
        id: "P001",
        title: "Machine-specific absolute path",
        description: "A literal refers to a personal directory or a machine-specific drive. It may not exist on another machine.",
        remediation: "Resolve paths relative to the project, or accept a configurable data directory.",
        severity: Severity::Warning,
        confidence: "medium",
        targets: &Target::ALL,
        support: "JavaScript, TypeScript, Python string literals; JSON, TOML and YAML quoted values",
        limitations: "No data flow or computed strings. Common system/container paths, docs, comments and fixture directories are excluded. Unquoted YAML and TOML multiline strings are not analyzed.",
    },
    Rule {
        id: "P003",
        title: "Import filename casing mismatch",
        description: "A relative import differs from actual directory entry casing and may fail on a case-sensitive filesystem.",
        remediation: "Match the spelling and casing of every directory and filename in the import.",
        severity: Severity::Error,
        confidence: "high",
        targets: &[Target::Linux],
        support: "JavaScript/TypeScript static import, export-from and require; extension and directory index resolution",
        limitations: "No aliases, dynamic imports, package exports, tsconfig paths or framework resolution. ASCII case comparison only. Linux is the case-sensitive target model; macOS volumes can also be case-sensitive.",
    },
    Rule {
        id: "P007",
        title: "Incompatible filename",
        description: "A filename or case collision is incompatible with a selected target's default filesystem conventions.",
        remediation: "Rename the entry and update references to use a portable, unambiguous filename.",
        severity: Severity::Error,
        confidence: "high",
        targets: &[Target::Windows, Target::Macos],
        support: "All discovered files and directories, including unsupported/binary files",
        limitations: "Windows device names, forbidden characters, trailing dots/spaces; ASCII case collisions for Windows/macOS. No Unicode normalization or filesystem length-limit analysis.",
    },
    Rule {
        id: "P009",
        title: "External local dependency",
        description: "A dependency uses an absolute local path or escapes the scanned project root.",
        remediation: "Use a registry dependency, a pinned Git source, or a relative path inside the workspace; scan the monorepo root when appropriate.",
        severity: Severity::Warning,
        confidence: "high",
        targets: &Target::ALL,
        support: "package.json, Cargo.toml, pyproject.toml (Poetry/uv), requirements.txt",
        limitations: "Static manifest paths only. No variable expansion, includes, custom package managers or computed dependency declarations. Relative workspace dependencies inside the root are accepted.",
    },
];

pub(crate) struct Source {
    pub path: String,
    pub text: String,
}
pub(crate) struct Context<'a> {
    pub root: &'a Path,
    pub config: &'a Config,
    pub report: &'a mut Report,
    pub resolver: crate::filesystem::CaseResolver,
}
impl Context<'_> {
    pub fn emit(
        &mut self,
        rule: &Rule,
        source: &Source,
        start: usize,
        end: usize,
        evidence: String,
        targets: &[Target],
    ) {
        let affected: Vec<_> = targets
            .iter()
            .filter(|t| self.config.scan.targets.contains(t))
            .copied()
            .collect();
        if affected.is_empty() {
            return;
        }
        let Some(severity) = self.config.severity(rule.id, rule.severity) else {
            return;
        };
        if self.config.suppress.iter().any(|s| {
            s.rule == rule.id
                && Glob::new(&s.path).is_ok_and(|g| g.compile_matcher().is_match(&source.path))
        }) {
            return;
        }
        let (line, column) = location(&source.text, start);
        let (end_line, end_column) = location(&source.text, end);
        self.report.findings.push(Finding {
            rule_id: rule.id.into(),
            severity,
            confidence: rule.confidence.into(),
            path: source.path.clone(),
            line,
            column,
            end_line,
            end_column,
            title: rule.title.into(),
            description: rule.description.into(),
            evidence,
            remediation: rule.remediation.into(),
            targets: affected,
        });
    }
    pub fn error(&mut self, message: String) {
        self.report.incomplete = true;
        self.report.errors.push(message);
    }
}
fn location(text: &str, offset: usize) -> (usize, usize) {
    let prefix = &text[..offset.min(text.len())];
    (
        prefix.bytes().filter(|b| *b == b'\n').count() + 1,
        prefix.rsplit('\n').next().unwrap_or("").chars().count() + 1,
    )
}

pub fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .components()
        .map(|c| c.as_os_str().to_string_lossy())
        .collect::<Vec<_>>()
        .join("/")
}

pub(crate) fn secret_name(name: &str) -> bool {
    let name = name.to_ascii_lowercase();
    let name = name.as_str();
    (name == ".env"
        || name.starts_with(".env.")
        || name.ends_with(".env")
        || name.ends_with(".pem")
        || name.ends_with(".key"))
        && ![".env.example", ".env.sample", ".env.template"].contains(&name)
}
fn supported(path: &Path) -> bool {
    matches!(
        path.extension().and_then(|s| s.to_str()),
        Some(
            "js" | "jsx"
                | "mjs"
                | "cjs"
                | "ts"
                | "tsx"
                | "mts"
                | "cts"
                | "py"
                | "json"
                | "toml"
                | "yaml"
                | "yml"
        )
    ) || path.file_name().is_some_and(|s| s == "requirements.txt")
}

pub fn scan(root: &Path, config: &Config) -> Result<Report, Box<dyn std::error::Error>> {
    config.validate()?;
    let root = root.canonicalize()?;
    if !root.is_dir() {
        return Err("scan path must be a directory".into());
    }
    let mut report = Report {
        schema_version: "1.0".into(),
        ..Report::default()
    };
    let entries = crate::traversal::discover(&root, config, &mut report)?;
    let mut ctx = Context {
        root: &root,
        config,
        report: &mut report,
        resolver: crate::filesystem::CaseResolver::new(root.clone()),
    };
    rules::filenames(&mut ctx, &entries);
    for path in &entries {
        let rel = relative(&root, path);
        let metadata = match fs::symlink_metadata(path) {
            Ok(m) => m,
            Err(e) => {
                ctx.error(format!("{rel}: {e}"));
                continue;
            }
        };
        if metadata.file_type().is_symlink() {
            skip(ctx.report, "symlink");
            continue;
        }
        if !metadata.is_file() {
            continue;
        }
        if !supported(path) {
            skip(ctx.report, "unsupported");
            continue;
        }
        if metadata.len() > config.scan.max_file_size {
            skip(ctx.report, "large");
            ctx.report.incomplete = true;
            continue;
        }
        // The extra byte detects growth after metadata without unbounded allocation.
        let mut bytes = Vec::new();
        match fs::File::open(path).and_then(|f| {
            f.take(config.scan.max_file_size.saturating_add(1))
                .read_to_end(&mut bytes)
        }) {
            Ok(_) => {}
            Err(e) => {
                ctx.error(format!("{rel}: {e}"));
                continue;
            }
        }
        if bytes.len() as u64 > config.scan.max_file_size {
            skip(ctx.report, "large");
            ctx.report.incomplete = true;
            continue;
        }
        if bytes.contains(&0) {
            skip(ctx.report, "binary");
            continue;
        }
        let text = match String::from_utf8(bytes) {
            Ok(t) => t,
            Err(_) => {
                skip(ctx.report, "invalid_utf8");
                ctx.report.incomplete = true;
                continue;
            }
        };
        let source = Source { path: rel, text };
        ctx.report.files_scanned += 1;
        rules::analyze(&mut ctx, &source, path);
    }
    ctx.report.findings.sort_by(|a, b| {
        (&a.path, a.line, a.column, &a.rule_id, &a.evidence).cmp(&(
            &b.path,
            b.line,
            b.column,
            &b.rule_id,
            &b.evidence,
        ))
    });
    ctx.report.errors.sort();
    Ok(report)
}
fn skip(report: &mut Report, reason: &str) {
    *report.skipped.entry(reason.into()).or_default() += 1;
}

/// Exposed for host-independent checks of names that cannot be created on Windows.
pub fn windows_incompatible(name: &str) -> bool {
    let base = name
        .split('.')
        .next()
        .unwrap_or("")
        .trim_end_matches(' ')
        .to_ascii_uppercase();
    ["CON", "PRN", "AUX", "NUL", "CONIN$", "CONOUT$"].contains(&base.as_str())
        || ["COM", "LPT"].iter().any(|prefix| {
            base.strip_prefix(prefix).is_some_and(|n| {
                ["1", "2", "3", "4", "5", "6", "7", "8", "9", "¹", "²", "³"].contains(&n)
            })
        })
        || name.ends_with([' ', '.'])
        || name.chars().any(|c| c < ' ' || "<>:\"/\\|?*".contains(c))
}

pub(crate) fn collisions(entries: &[PathBuf], root: &Path) -> BTreeMap<String, Vec<PathBuf>> {
    let mut groups: BTreeMap<String, Vec<PathBuf>> = BTreeMap::new();
    for path in entries {
        groups
            .entry(relative(root, path).to_ascii_lowercase())
            .or_default()
            .push(path.clone());
    }
    groups.retain(|_, v| v.len() > 1);
    groups
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn case_collisions_include_parent_directories_on_any_host() {
        let root = Path::new("repo");
        let entries = ["Lib", "lib", "src/A.ts", "src/a.ts", "src/normal.ts"].map(|p| root.join(p));
        let groups = collisions(&entries, root);
        assert_eq!(groups.len(), 2);
        assert_eq!(groups["lib"].len(), 2);
        assert_eq!(groups["src/a.ts"].len(), 2);
    }
}
