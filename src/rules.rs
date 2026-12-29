use crate::{
    diagnostics::Target,
    languages,
    scanner::{Context, RULES, Source, collisions, relative, windows_incompatible},
};
use std::{
    collections::BTreeMap,
    ops::Range,
    path::{Component, Path, PathBuf},
};
use toml::de::{DeTable, DeValue};

pub(crate) fn filenames(ctx: &mut Context<'_>, entries: &[PathBuf]) {
    let rule = &RULES[2];
    for path in entries {
        let name = path.file_name().unwrap_or_default().to_string_lossy();
        if windows_incompatible(&name) {
            let source = Source {
                path: relative(ctx.root, path),
                text: String::new(),
            };
            ctx.emit(
                rule,
                &source,
                0,
                0,
                "Entry has a Windows-reserved name, character or suffix.".into(),
                &[Target::Windows],
            );
        }
    }
    for group in collisions(entries, ctx.root).values() {
        for path in group {
            let source = Source {
                path: relative(ctx.root, path),
                text: String::new(),
            };
            ctx.emit(
                rule,
                &source,
                0,
                0,
                "Multiple entries have the same ASCII case-insensitive path.".into(),
                &[Target::Windows, Target::Macos],
            );
        }
    }
}

pub(crate) fn analyze(ctx: &mut Context<'_>, source: &Source, path: &Path) {
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("");
    let js = matches!(
        ext,
        "js" | "jsx" | "mjs" | "cjs" | "ts" | "tsx" | "mts" | "cts"
    );
    let syntax = match ext {
        "py" => Some(languages::Syntax::Python),
        "json" => Some(languages::Syntax::Json),
        "toml" => Some(languages::Syntax::Toml),
        "yaml" | "yml" => Some(languages::Syntax::Yaml),
        _ if js => Some(languages::Syntax::JavaScript),
        _ => None,
    };
    let tokens = syntax
        .map(|syntax| languages::tokens(&source.text, syntax))
        .unwrap_or_default();
    for token in &tokens {
        if !token.string {
            continue;
        }
        if personal_path(&token.text) {
            ctx.emit(
                &RULES[0],
                source,
                token.start,
                token.end,
                "Machine-specific absolute path literal (value redacted).".into(),
                &Target::ALL,
            );
        }
    }
    if js
        && ctx.config.scan.targets.contains(&Target::Linux)
        && ctx.config.severity("P003", RULES[1].severity).is_some()
    {
        for import in languages::imports(&tokens) {
            if !import.text.starts_with('.') || import.text.contains(['?', '#', '\\']) {
                continue;
            }
            let parent = path.parent().unwrap_or(ctx.root).to_path_buf();
            match resolve_import(ctx, &parent, &import.text) {
                Ok(Some(actual)) => ctx.emit(
                    &RULES[1],
                    source,
                    import.start,
                    import.end,
                    format!("Import casing differs from {}", relative(ctx.root, &actual)),
                    &[Target::Linux],
                ),
                Err(e) => ctx.error(format!("{}: cannot resolve import: {e}", source.path)),
                _ => {}
            }
        }
    }
    let filename = path.file_name().and_then(|s| s.to_str()).unwrap_or("");
    if ctx.config.severity("P009", RULES[3].severity).is_none() {
        return;
    }
    match filename {
        "package.json" => {
            if npm_dependencies(ctx, source, path).is_err() {
                ctx.error(format!(
                    "{}: invalid JSON manifest or dependency structure",
                    source.path
                ));
            }
        }
        "Cargo.toml" | "pyproject.toml" => match DeTable::parse(&source.text) {
            Ok(table) => {
                let value = DeValue::Table(table.into_inner());
                if filename == "Cargo.toml" {
                    cargo_dependencies(ctx, source, path, &value);
                } else {
                    python_dependencies(ctx, source, path, &value);
                }
            }
            Err(_) => ctx.error(format!("{}: invalid TOML manifest", source.path)),
        },
        "requirements.txt" => {
            for line in source.text.lines() {
                let line = line.trim();
                if line.is_empty() || line.starts_with('#') {
                    continue;
                }
                let spec = line
                    .strip_prefix("-e ")
                    .or_else(|| line.strip_prefix("--editable "))
                    .unwrap_or(line)
                    .trim();
                let spec = spec.split(" #").next().unwrap_or(spec).trim();
                let local = spec.split_once('@').map_or(spec, |(_, s)| s.trim());
                let decoded = local.strip_prefix("file:").map(decode_path);
                let local = decoded.as_deref().unwrap_or(local);
                if local.starts_with('.') || absolute(local) || local.starts_with("~/") {
                    let start = spec.as_ptr() as usize - source.text.as_ptr() as usize;
                    dependency(ctx, source, path, local, start..start + spec.len());
                }
            }
        }
        _ => {}
    }
}

fn personal_path(value: &str) -> bool {
    let path = value.replace('\\', "/");
    if path.contains("://") || path.contains(['\n', '\r']) {
        return false;
    }
    if path.starts_with("/home/") || path.starts_with("/Users/") {
        return path
            .split('/')
            .nth(2)
            .is_some_and(|user| !user.is_empty() && !user.contains(['$', '{', '<', '*']));
    }
    if path.starts_with("/workspaces/")
        || path.starts_with("/app/")
        || path.starts_with("/usr/")
        || path.starts_with("/etc/")
    {
        return false;
    }
    if path.len() > 3
        && path.as_bytes()[0].is_ascii_alphabetic()
        && path.as_bytes()[1] == b':'
        && path.as_bytes()[2] == b'/'
    {
        let tail = path[3..].to_ascii_lowercase();
        return ![
            "windows/",
            "program files/",
            "program files (x86)/",
            "programdata/",
        ]
        .iter()
        .any(|p| tail.starts_with(p));
    }
    ["/workspace/", "/projects/", "/development/"]
        .iter()
        .any(|p| path.starts_with(p))
}

fn absolute(path: &str) -> bool {
    path.starts_with('/')
        || path.starts_with('\\')
        || (path.len() >= 2
            && path.as_bytes()[0].is_ascii_alphabetic()
            && path.as_bytes()[1] == b':')
}

fn npm_dependencies(ctx: &mut Context<'_>, source: &Source, manifest: &Path) -> Result<(), ()> {
    type RawMap<'a> = BTreeMap<String, &'a serde_json::value::RawValue>;
    let root: RawMap<'_> = serde_json::from_str(&source.text).map_err(|_| ())?;
    for section in [
        "dependencies",
        "devDependencies",
        "optionalDependencies",
        "peerDependencies",
    ] {
        let Some(raw) = root.get(section) else {
            continue;
        };
        let dependencies: RawMap<'_> = serde_json::from_str(raw.get()).map_err(|_| ())?;
        for raw in dependencies.values() {
            let value: String = serde_json::from_str(raw.get()).map_err(|_| ())?;
            let (local, encoded) = if let Some(local) = value.strip_prefix("file:") {
                (local, true)
            } else if let Some(local) = value.strip_prefix("link:") {
                (local, false)
            } else {
                continue;
            };
            let local = if encoded {
                decode_path(local)
            } else {
                local.to_owned()
            };
            // Borrowed RawValue retains the exact slice of the original JSON document.
            let start = raw.get().as_ptr() as usize - source.text.as_ptr() as usize;
            dependency(
                ctx,
                source,
                manifest,
                &local,
                start..start + raw.get().len(),
            );
        }
    }
    Ok(())
}

fn dependency(
    ctx: &mut Context<'_>,
    source: &Source,
    manifest: &Path,
    local: &str,
    range: Range<usize>,
) {
    let local = local.replace('\\', "/");
    if local.contains(['$', '{', '}']) {
        return;
    }
    let external = absolute(&local) || local == "~" || local.starts_with("~/") || {
        let mut depth = manifest
            .parent()
            .unwrap_or(ctx.root)
            .strip_prefix(ctx.root)
            .map_or(0, |p| p.components().count());
        let mut escapes = false;
        for component in local.split('/') {
            match component {
                "" | "." => {}
                ".." => {
                    if depth == 0 {
                        escapes = true;
                        break;
                    }
                    depth -= 1;
                }
                _ => depth += 1,
            }
        }
        escapes
    };
    if external {
        ctx.emit(
            &RULES[3],
            source,
            range.start,
            range.end,
            "Dependency resolves to an absolute path or outside the project (value redacted)."
                .into(),
            &Target::ALL,
        );
    }
}

fn decode_path(value: &str) -> String {
    let mut bytes = Vec::new();
    let b = value.as_bytes();
    let mut i = 0;
    while i < b.len() {
        if b[i] == b'%'
            && i + 2 < b.len()
            && let (Some(a), Some(c)) = (
                (b[i + 1] as char).to_digit(16),
                (b[i + 2] as char).to_digit(16),
            )
        {
            bytes.push((a * 16 + c) as u8);
            i += 3;
            continue;
        }
        bytes.push(b[i]);
        i += 1;
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

fn cargo_dependencies(ctx: &mut Context<'_>, source: &Source, path: &Path, value: &DeValue<'_>) {
    cargo_sections(ctx, source, path, value);
    if let Some(workspace) = value.get("workspace") {
        cargo_sections(ctx, source, path, workspace.get_ref());
    }
    if let Some(targets) = value.get("target").and_then(|v| v.get_ref().as_table()) {
        for target in targets.values() {
            cargo_sections(ctx, source, path, target.get_ref());
        }
    }
    if let Some(registries) = value.get("patch").and_then(|v| v.get_ref().as_table()) {
        for dependencies in registries.values() {
            cargo_map(ctx, source, path, dependencies.get_ref());
        }
    }
    if let Some(dependencies) = value.get("replace") {
        cargo_map(ctx, source, path, dependencies.get_ref());
    }
}
fn cargo_sections(ctx: &mut Context<'_>, source: &Source, path: &Path, value: &DeValue<'_>) {
    for key in ["dependencies", "dev-dependencies", "build-dependencies"] {
        if let Some(dependencies) = value.get(key) {
            cargo_map(ctx, source, path, dependencies.get_ref());
        }
    }
}
fn cargo_map(ctx: &mut Context<'_>, source: &Source, path: &Path, value: &DeValue<'_>) {
    let Some(table) = value.as_table() else {
        ctx.error(format!("{}: invalid Cargo dependency table", source.path));
        return;
    };
    for dependency in table.values() {
        let value = dependency.get_ref();
        if value.as_str().is_none() && value.as_table().is_none() {
            ctx.error(format!(
                "{}: invalid Cargo dependency declaration",
                source.path
            ));
        } else {
            path_field(ctx, source, path, value);
        }
    }
}
fn path_field(ctx: &mut Context<'_>, source: &Source, path: &Path, value: &DeValue<'_>) {
    if let Some(local) = value.get("path") {
        if let Some(text) = local.get_ref().as_str() {
            dependency(ctx, source, path, text, local.span());
        } else {
            ctx.error(format!(
                "{}: invalid path dependency declaration",
                source.path
            ));
        }
    }
}
fn python_dependencies(ctx: &mut Context<'_>, source: &Source, path: &Path, value: &DeValue<'_>) {
    if let Some(project) = value.get("project") {
        if let Some(deps) = project
            .get_ref()
            .get("dependencies")
            .and_then(|v| v.get_ref().as_array())
        {
            pep508(ctx, source, path, deps);
        }
        if let Some(groups) = project
            .get_ref()
            .get("optional-dependencies")
            .and_then(|v| v.get_ref().as_table())
        {
            for deps in groups.values().filter_map(|v| v.get_ref().as_array()) {
                pep508(ctx, source, path, deps);
            }
        }
    }
    if let Some(groups) = value
        .get("dependency-groups")
        .and_then(|v| v.get_ref().as_table())
    {
        for deps in groups.values().filter_map(|v| v.get_ref().as_array()) {
            pep508(ctx, source, path, deps);
        }
    }
    if let Some(tool) = value.get("tool") {
        if let Some(poetry) = tool.get_ref().get("poetry") {
            poetry_paths(ctx, source, path, poetry.get_ref());
        }
        if let Some(sources) = tool
            .get_ref()
            .get("uv")
            .and_then(|v| v.get_ref().get("sources"))
            .and_then(|v| v.get_ref().as_table())
        {
            for dep in sources.values() {
                path_field(ctx, source, path, dep.get_ref());
                if let Some(options) = dep.get_ref().as_array() {
                    for dep in options {
                        path_field(ctx, source, path, dep.get_ref());
                    }
                }
            }
        }
    }
}
fn poetry_paths(ctx: &mut Context<'_>, source: &Source, path: &Path, value: &DeValue<'_>) {
    if let Some(table) = value.as_table() {
        for (key, value) in table {
            if key.get_ref() == "dependencies" || key.get_ref() == "dev-dependencies" {
                if let Some(deps) = value.get_ref().as_table() {
                    for dep in deps.values() {
                        path_field(ctx, source, path, dep.get_ref());
                    }
                }
            } else if key.get_ref() == "group"
                && let Some(groups) = value.get_ref().as_table()
            {
                for group in groups.values() {
                    poetry_paths(ctx, source, path, group.get_ref());
                }
            }
        }
    }
}
fn pep508(
    ctx: &mut Context<'_>,
    source: &Source,
    path: &Path,
    deps: &[toml::Spanned<DeValue<'_>>],
) {
    for dep in deps {
        if let Some(text) = dep.get_ref().as_str()
            && let Some((_, local)) = text.split_once('@')
        {
            let local = local.trim().split(';').next().unwrap_or("").trim();
            if let Some(local) = local.strip_prefix("file:") {
                dependency(ctx, source, path, &decode_path(local), dep.span());
            }
        }
    }
}

fn resolve_import(
    ctx: &mut Context<'_>,
    parent: &Path,
    import: &str,
) -> std::io::Result<Option<PathBuf>> {
    let joined = parent.join(import);
    let mut normalized = PathBuf::new();
    for c in joined.components() {
        match c {
            Component::ParentDir => {
                normalized.pop();
            }
            Component::CurDir => {}
            _ => normalized.push(c),
        }
    }
    let Ok(_) = normalized.strip_prefix(ctx.root) else {
        return Ok(None);
    };
    let base = relative(ctx.root, &normalized);
    let mut candidates = vec![base.clone()];
    let extension = Path::new(&base).extension().and_then(|s| s.to_str());
    if extension.is_none() {
        for ext in ["ts", "tsx", "js", "jsx", "mts", "cts", "mjs", "cjs", "json"] {
            candidates.push(format!("{base}.{ext}"));
        }
    } else if matches!(extension, Some("js" | "jsx" | "mjs" | "cjs")) {
        let stem = base
            .rsplit_once('.')
            .map_or(base.as_str(), |(stem, _)| stem);
        let replacements: &[&str] = match extension {
            Some("mjs") => &["mts"],
            Some("cjs") => &["cts"],
            _ => &["ts", "tsx"],
        };
        for ext in replacements {
            candidates.push(format!("{stem}.{ext}"));
        }
    }
    for ext in ["ts", "tsx", "js", "jsx", "mts", "cts", "mjs", "cjs"] {
        candidates.push(format!("{base}/index.{ext}"));
    }
    let mut mismatch = None;
    for candidate in candidates {
        if let Some(actual) = ctx.resolver.resolve(&candidate)?
            && actual.is_file
        {
            if !actual.mismatch {
                return Ok(None);
            }
            if mismatch.is_none() {
                mismatch = Some(actual.path);
            }
        }
    }
    Ok(mismatch)
}
