use crate::{
    config::Config,
    diagnostics::Report,
    filesystem::read_text,
    scanner::{relative, secret_name},
};
use globset::{Glob, GlobSetBuilder};
use ignore::gitignore::{Gitignore, GitignoreBuilder};
use std::{
    fs,
    path::{Path, PathBuf},
    sync::Arc,
};

struct IgnoreRules {
    parent: Option<Arc<IgnoreRules>>,
    git: Option<Gitignore>,
    ordinary: Option<Gitignore>,
}
impl IgnoreRules {
    fn ignored(&self, path: &Path, directory: bool) -> bool {
        // .ignore has priority over .gitignore, then the nearest file wins.
        for ordinary in [true, false] {
            let mut node = Some(self);
            while let Some(rules) = node {
                let matcher = if ordinary {
                    &rules.ordinary
                } else {
                    &rules.git
                };
                if let Some(matcher) = matcher {
                    let result = matcher.matched(path, directory);
                    if !result.is_none() {
                        return result.is_ignore();
                    }
                }
                node = rules.parent.as_deref();
            }
        }
        false
    }
}

pub(crate) fn discover(
    root: &Path,
    config: &Config,
    report: &mut Report,
) -> Result<Vec<PathBuf>, Box<dyn std::error::Error>> {
    let mut builder = GlobSetBuilder::new();
    for pattern in &config.scan.exclude {
        builder.add(Glob::new(pattern)?);
    }
    let excludes = builder.build()?;
    let mut entries = Vec::new();
    let mut pending = vec![(root.to_path_buf(), None)];
    while let Some((directory, parent)) = pending.pop() {
        let rules = Arc::new(IgnoreRules {
            parent,
            git: load_ignore(root, &directory, ".gitignore", report),
            ordinary: load_ignore(root, &directory, ".ignore", report),
        });
        let children = match fs::read_dir(&directory) {
            Ok(children) => children,
            Err(_) => {
                error(
                    report,
                    format!("{}: cannot read directory", relative(root, &directory)),
                );
                continue;
            }
        };
        for child in children {
            let child = match child {
                Ok(child) => child,
                Err(_) => {
                    error(
                        report,
                        format!(
                            "{}: cannot read directory entry",
                            relative(root, &directory)
                        ),
                    );
                    continue;
                }
            };
            let path = child.path();
            let Some(name) = child.file_name().to_str().map(str::to_owned) else {
                error(
                    report,
                    format!(
                        "{}: entry name cannot be represented as UTF-8",
                        relative(root, &directory)
                    ),
                );
                continue;
            };
            let kind = match child.file_type() {
                Ok(kind) => kind,
                Err(_) => {
                    error(
                        report,
                        format!("{}: cannot read entry type", relative(root, &path)),
                    );
                    continue;
                }
            };
            let rel = relative(root, &path);
            let conventional = name.to_ascii_lowercase();
            let excluded = secret_name(&name)
                || conventional == ".git"
                || config.scan.default_excludes
                    && kind.is_dir()
                    && [
                        "node_modules",
                        "target",
                        ".venv",
                        "venv",
                        "dist",
                        "build",
                        "__pycache__",
                        "fixtures",
                        "__fixtures__",
                    ]
                    .contains(&conventional.as_str())
                || excludes.is_match(&rel)
                || excludes.is_match(format!("{rel}/"));
            if excluded {
                *report.skipped.entry("excluded_entries".into()).or_default() += 1;
                continue;
            }
            if rules.ignored(&path, kind.is_dir()) {
                *report.skipped.entry("ignored_entries".into()).or_default() += 1;
                continue;
            }
            if kind.is_dir() && !kind.is_symlink() {
                pending.push((path.clone(), Some(Arc::clone(&rules))));
            }
            entries.push(path);
        }
    }
    entries.sort();
    Ok(entries)
}

fn load_ignore(
    root: &Path,
    directory: &Path,
    name: &str,
    report: &mut Report,
) -> Option<Gitignore> {
    let path = directory.join(name);
    let text = match read_text(&path, 1_048_576) {
        Ok(text) => text,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return None,
        Err(_) => {
            error(
                report,
                format!(
                    "{}: ignore file must be readable, regular UTF-8, not a link, and at most 1 MiB",
                    relative(root, &path)
                ),
            );
            return None;
        }
    };
    let mut builder = GitignoreBuilder::new(directory);
    for (index, line) in text.lines().enumerate() {
        if builder.add_line(Some(path.clone()), line).is_err() {
            error(
                report,
                format!(
                    "{}:{}: invalid ignore pattern",
                    relative(root, &path),
                    index + 1
                ),
            );
        }
    }
    match builder.build() {
        Ok(matcher) => Some(matcher),
        Err(_) => {
            error(
                report,
                format!("{}: cannot compile ignore patterns", relative(root, &path)),
            );
            None
        }
    }
}
fn error(report: &mut Report, message: String) {
    report.incomplete = true;
    report.errors.push(message);
}
