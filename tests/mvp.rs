use std::{
    fs,
    path::Path,
    process::{Command, Output},
};
use tempfile::TempDir;
use untether::{
    config::Config,
    diagnostics::{Severity, Target},
    scanner::{self, scan},
};

fn write(root: &Path, path: &str, text: impl AsRef<[u8]>) {
    let path = root.join(path);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, text).unwrap();
}
fn cli(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_untether"))
        .current_dir(root)
        .args(args)
        .output()
        .unwrap()
}
fn only(root: &Path, rule: &str) -> Vec<untether::diagnostics::Finding> {
    scan(root, &Config::default())
        .unwrap()
        .findings
        .into_iter()
        .filter(|f| f.rule_id == rule)
        .collect()
}

#[test]
fn personal_paths_and_source_ranges() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "main.ts",
        include_str!("fixtures/p001/problem.ts"),
    );
    let found = only(root.path(), "P001");
    assert_eq!(found.len(), 4);
    assert_eq!((found[0].line, found[0].column), (1, 23));
    assert_eq!(found[0].path, "main.ts");
    assert_eq!(found[0].severity, Severity::Warning);
    assert_eq!(found[0].targets, Target::ALL);
    assert!(
        found
            .iter()
            .all(|f| !f.remediation.is_empty() && f.end_column > f.column)
    );
}
#[test]
fn intentional_paths_comments_urls_and_templates_are_clean() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "main.ts",
        include_str!("fixtures/p001/valid.ts"),
    );
    assert!(only(root.path(), "P001").is_empty());
}
#[test]
fn python_docstrings_comments_and_escaped_paths() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "main.py",
        "'''/home/alex/docs'''\n# '/home/alex/comment'\np = r'C:\\Users\\alex\\data'\nq = '/home/alex/data'\n",
    );
    let found = only(root.path(), "P001");
    assert_eq!(found.len(), 2);
    assert_eq!(found[0].line, 3);
}
#[test]
fn quoted_configuration_values_and_multiline_exclusions() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "config.yaml",
        "# example: '/home/alex/docs'\npath: '/home/alex/data'\n",
    );
    write(
        root.path(),
        "data.json",
        r#"{"path": "C:\\Users\\alex\\file"}"#,
    );
    write(
        root.path(),
        "config.toml",
        "path = '/Users/alex/data'\nexample = '''/home/alex/docs'''\n",
    );
    assert_eq!(only(root.path(), "P001").len(), 3);
}
#[test]
fn malformed_strings_unicode_and_terminal_controls_do_not_panic() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "main.ts",
        "const 🦀 = 'unclosed\nconst path = '/home/alex/data';\nconst p = \"/home/alex/\u{1b}[31msecret\";",
    );
    let found = only(root.path(), "P001");
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|f| !f.evidence.contains("secret")));
    assert_eq!(
        untether::diagnostics::safe("a\u{1b}[31m\nb"),
        "a\\u{1b}[31m\\nb"
    );
}
#[test]
fn casing_compares_actual_entry_names_on_every_host() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "src/main.ts",
        include_str!("fixtures/p003/problem.ts"),
    );
    write(root.path(), "src/utils.ts", "export const utils = 1;");
    write(root.path(), "src/Lib/index.ts", "export const nested = 1;");
    write(root.path(), "src/other.ts", "export {};");
    let found = only(root.path(), "P003");
    assert_eq!(found.len(), 3);
    assert!(found[1].evidence.contains("src/Lib/index.ts"));
    assert!(found[2].evidence.contains("src/other.ts"));
}
#[test]
fn correct_casing_aliases_dynamic_imports_and_comments_are_clean() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "src/main.ts",
        include_str!("fixtures/p003/valid.ts"),
    );
    write(root.path(), "src/utils.ts", "");
    write(root.path(), "src/Lib/index.ts", "");
    write(root.path(), "src/other.ts", "");
    assert!(only(root.path(), "P003").is_empty());
}
#[test]
fn case_of_parent_directories_and_side_effect_imports() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "src/main.ts",
        "import '../lib/helper';\nimport '../Lib/helper';\nimport '../Lib/missing';\nimport '../../Outside';",
    );
    write(root.path(), "Lib/helper.ts", "");
    assert_eq!(only(root.path(), "P003").len(), 1);
}
#[test]
fn target_is_independent_of_host() {
    let root = TempDir::new().unwrap();
    write(root.path(), "main.ts", "import './Utils';");
    write(root.path(), "utils.ts", "");
    let mut config = Config::default();
    config.scan.targets = vec![Target::Windows];
    assert!(scan(root.path(), &config).unwrap().findings.is_empty());
    config.scan.targets = vec![Target::Linux];
    assert_eq!(scan(root.path(), &config).unwrap().findings.len(), 1);
}
#[test]
fn windows_reserved_names_are_checked_without_host_filesystem() {
    for name in [
        "CON",
        "con.txt",
        "NUL.log",
        "aux",
        "COM1.rs",
        "lpt9",
        "COM¹.txt",
        "LPT²",
        "foo.",
        "foo ",
        "a:b",
        "a?b",
        "a\u{1}b",
        "CONIN$",
        "CON .txt",
    ] {
        assert!(scanner::windows_incompatible(name), "{name}");
    }
    for name in [
        "console.ts",
        "COM0",
        "COM10",
        "lpt0.txt",
        "auxiliary",
        "normal.ts",
        "a-b_c.txt",
        "file.name",
    ] {
        assert!(!scanner::windows_incompatible(name), "{name}");
    }
}

#[test]
fn regular_expressions_and_computed_requires_are_not_static_imports() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "main.ts",
        r#"const pattern = /require('./Utils')/;
const pathPattern = /"C:\\Users\\alex\\data"/;
const dynamic = require('./Utils' + suffix);
obj.require('./Utils');
"#,
    );
    write(root.path(), "utils.ts", "");
    let report = scan(root.path(), &Config::default()).unwrap();
    assert!(report.findings.is_empty());
}

#[test]
fn interpolated_python_paths_and_deeply_malformed_toml_are_safe() {
    let root = TempDir::new().unwrap();
    write(root.path(), "main.py", "path = f'/home/alex/{name}'\n");
    assert!(only(root.path(), "P001").is_empty());
    write(
        root.path(),
        "Cargo.toml",
        format!("value = {}0{}", "[".repeat(200), "]".repeat(200)),
    );
    let out = cli(root.path(), &["scan", "--format", "json"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(serde_json::from_slice::<serde_json::Value>(&out.stdout).is_ok());
}

#[test]
fn invalid_configuration_never_echoes_a_value() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "untether.toml",
        "[scan]\nexclude = 'supersecret'\n",
    );
    let out = cli(root.path(), &["scan"]);
    assert_eq!(out.status.code(), Some(2));
    assert!(!String::from_utf8_lossy(&out.stderr).contains("supersecret"));
    write(
        root.path(),
        "untether.toml",
        "[rules]\nP001 = 'supersecret'\n",
    );
    let out = cli(root.path(), &["scan"]);
    assert!(!String::from_utf8_lossy(&out.stderr).contains("supersecret"));
}

#[test]
fn unicode_literals_that_start_with_an_ascii_letter_do_not_panic() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "main.ts",
        "const value = 'a🦀unicode';\nconst path = '/home/алекс/данные';\n",
    );
    let report = scan(root.path(), &Config::default()).unwrap();
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].line, 2);
}
#[cfg(unix)]
#[test]
fn incompatible_names_and_directory_collisions() {
    let root = TempDir::new().unwrap();
    write(root.path(), "NUL.txt", "");
    write(root.path(), "CON/file.ts", "");
    write(root.path(), "src/A.ts", "");
    write(root.path(), "src/a.ts", "");
    write(root.path(), "Lib/a.ts", "");
    write(root.path(), "lib/b.ts", "");
    let case_sensitive = fs::read_dir(root.path().join("src")).unwrap().count() == 2;
    assert_eq!(
        only(root.path(), "P007").len(),
        if case_sensitive { 6 } else { 2 }
    );
    let mut config = Config::default();
    config.scan.targets = vec![Target::Linux];
    assert!(scan(root.path(), &config).unwrap().findings.is_empty());
}
#[test]
fn external_npm_dependencies_and_valid_workspaces() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "package.json",
        include_str!("fixtures/p009/problem.json"),
    );
    assert_eq!(only(root.path(), "P009").len(), 3);
    write(
        root.path(),
        "package.json",
        include_str!("fixtures/p009/valid.json"),
    );
    write(
        root.path(),
        "packages/ui/package.json",
        r#"{"dependencies":{"core":"file:../core"}}"#,
    );
    assert!(only(root.path(), "P009").is_empty());
}
#[test]
fn encoded_parent_paths_and_file_urls_are_external() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "package.json",
        r#"{"dependencies":{"x":"file:%2e%2e/sibling","y":"file:///C:/Users/alex/pkg","z":"link:../../pkg"}}"#,
    );
    assert_eq!(only(root.path(), "P009").len(), 3);
}
#[test]
fn cargo_workspaces_target_dependencies_and_patches() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "Cargo.toml",
        "[workspace]\nmembers = ['packages/core']\n[workspace.dependencies]\ncore = { path = 'packages/core' }\n[target.'cfg(windows)'.dependencies]\nx = { path = '../external' }\n[patch.crates-io]\ny = { path = '/home/alex/patch' }\n",
    );
    write(
        root.path(),
        "packages/core/Cargo.toml",
        "[dependencies]\nx = { path = '../other' }\ncore.workspace = true\n",
    );
    assert_eq!(only(root.path(), "P009").len(), 2);
}
#[test]
fn python_manifests_and_editable_requirements() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "pyproject.toml",
        "[project]\ndependencies = ['a @ file:///home/alex/a', 'safe>=1']\n[project.optional-dependencies]\ndev = ['b @ file:../b']\n[tool.poetry.dependencies]\nx = {path = 'packages/x'}\n[tool.poetry.group.dev.dependencies]\ny = {path = '../y'}\n[tool.uv.sources]\nz = {path = '../z'}\n",
    );
    write(
        root.path(),
        "requirements.txt",
        "# -e ../example\n-e ../external\n--editable ./packages/local\npkg @ file:///home/alex/pkg\nsafe==1.0\nhttps://example.com/archive.whl\n",
    );
    assert_eq!(only(root.path(), "P009").len(), 6);
}
#[test]
fn malformed_manifests_are_incomplete_and_do_not_leak_values() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "package.json",
        r#"{"dependencies": {"token": "supersecret",}}"#,
    );
    write(
        root.path(),
        "Cargo.toml",
        "[dependencies\ntoken = 'supersecret'\n",
    );
    let report = scan(root.path(), &Config::default()).unwrap();
    assert!(report.incomplete);
    assert_eq!(report.errors.len(), 2);
    assert!(
        !serde_json::to_string(&report)
            .unwrap()
            .contains("supersecret")
    );
}
#[test]
fn empty_repository_and_default_command() {
    let root = TempDir::new().unwrap();
    let report = scan(root.path(), &Config::default()).unwrap();
    assert_eq!(report.files_scanned, 0);
    assert!(!report.incomplete);
    assert_eq!(cli(root.path(), &[]).status.code(), Some(0));
}
#[test]
fn gitignore_and_ignore_apply_without_a_git_repository() {
    let root = TempDir::new().unwrap();
    write(root.path(), ".gitignore", "ignored.ts\nignored-dir/\n");
    write(root.path(), ".ignore", "other.ts\n");
    for name in [
        "ignored.ts",
        "ignored-dir/main.ts",
        "other.ts",
        "node_modules/pkg/main.ts",
        "target/main.ts",
        "fixtures/bad.ts",
    ] {
        write(root.path(), name, "const p = '/home/alex/path';");
    }
    write(root.path(), "main.ts", "");
    let report = scan(root.path(), &Config::default()).unwrap();
    assert!(report.findings.is_empty());
    assert_eq!(report.files_scanned, 1);
    assert!(!report.incomplete);
}
#[test]
fn negated_ignore_rules_work() {
    let root = TempDir::new().unwrap();
    write(root.path(), ".gitignore", "*.ts\n!keep.ts\n");
    write(root.path(), "ignored.ts", "const p = '/home/alex/path';");
    write(root.path(), "keep.ts", "const p = '/home/alex/path';");
    let found = only(root.path(), "P001");
    assert_eq!(found.len(), 1);
    assert_eq!(found[0].path, "keep.ts");
}
#[test]
fn secrets_are_never_read_or_returned_in_diagnostics() {
    let root = TempDir::new().unwrap();
    for name in [
        ".env",
        ".env.local",
        "prod.env",
        "certificate.pem",
        "private.key",
    ] {
        write(root.path(), name, "SECRET=/home/alex/supersecret");
    }
    write(
        root.path(),
        "main.ts",
        "const p = '/home/alex/supersecret';",
    );
    let out = cli(root.path(), &["scan", ".", "--format", "json"]);
    assert_eq!(out.status.code(), Some(1));
    let report: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(report["files_scanned"], 1);
    assert!(!String::from_utf8_lossy(&out.stdout).contains("supersecret"));
}
#[test]
fn invalid_utf8_binary_and_large_files_are_counted() {
    let root = TempDir::new().unwrap();
    write(root.path(), "invalid.ts", [0xff]);
    write(root.path(), "binary.ts", [0, 1, 2]);
    write(root.path(), "large.ts", vec![b' '; 101]);
    let mut config = Config::default();
    config.scan.max_file_size = 100;
    let report = scan(root.path(), &config).unwrap();
    assert!(report.incomplete);
    for reason in ["invalid_utf8", "binary", "large"] {
        assert_eq!(report.skipped[reason], 1);
    }
    assert_eq!(report.files_scanned, 0);
}
#[test]
fn configuration_exclusions_suppression_and_severity() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "untether.toml",
        "[scan]\nexclude = ['vendor/**']\n[rules]\nP001 = 'error'\n[[suppress]]\nrule = 'P001'\npath = 'intentional.ts'\n",
    );
    for name in ["main.ts", "intentional.ts", "vendor/bad.ts"] {
        write(root.path(), name, "const p = '/home/alex/path';");
    }
    let config = Config::load(root.path()).unwrap();
    let report = scan(root.path(), &config).unwrap();
    assert_eq!(report.findings.len(), 1);
    assert_eq!(report.findings[0].severity, Severity::Error);
    assert_eq!(report.findings[0].path, "main.ts");
}
#[test]
fn configuration_rejects_unknown_keys_rules_and_invalid_values() {
    let root = TempDir::new().unwrap();
    for text in [
        "unknown = true",
        "[scan]\nunknown = 1",
        "[rules]\nP999 = 'warning'",
        "[rules]\nP001 = 'fatal'",
        "[scan]\nmax_file_size = 0",
        "[scan]\ntargets = []",
        "[scan]\nexclude = ['[']",
        "[[suppress]]\nrule = 'P999'\npath = '**'",
    ] {
        write(root.path(), "untether.toml", text);
        assert!(Config::load(root.path()).is_err(), "{text}");
        assert_eq!(cli(root.path(), &["scan"]).status.code(), Some(2));
    }
}
#[test]
fn disabling_rules_and_default_exclusion_override() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "fixtures/bad.ts",
        "const p = '/home/alex/path';",
    );
    let out = cli(
        root.path(),
        &["scan", "--no-default-excludes", "--format", "json"],
    );
    assert_eq!(out.status.code(), Some(1));
    write(
        root.path(),
        "untether.toml",
        "[scan]\ndefault_excludes = false\n[rules]\nP001 = 'off'\n",
    );
    assert!(
        scan(root.path(), &Config::load(root.path()).unwrap())
            .unwrap()
            .findings
            .is_empty()
    );
}
#[test]
fn json_sarif_and_exit_thresholds() {
    let root = TempDir::new().unwrap();
    write(root.path(), "main.ts", "const p = '/home/alex/path';");
    let out = cli(root.path(), &["scan", "--format", "json"]);
    assert_eq!(out.status.code(), Some(1));
    assert!(out.stderr.is_empty());
    let json: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(json["schema_version"], "1.0");
    assert_eq!(json["findings"][0]["rule_id"], "P001");
    assert_eq!(
        cli(root.path(), &["scan", "--fail-on", "error"])
            .status
            .code(),
        Some(0)
    );
    let out = cli(root.path(), &["scan", "--format", "sarif", "--quiet"]);
    let sarif: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(sarif["version"], "2.1.0");
    assert_eq!(sarif["runs"][0]["results"][0]["ruleId"], "P001");
    assert_eq!(
        sarif["runs"][0]["invocations"][0]["executionSuccessful"],
        true
    );
    write(root.path(), "broken.ts", [0xff]);
    assert_eq!(
        cli(root.path(), &["scan", "--fail-on", "error"])
            .status
            .code(),
        Some(2)
    );
}
#[test]
fn deterministic_ordering_and_read_only_scans() {
    let root = TempDir::new().unwrap();
    for name in ["z.ts", "a.ts", "src/m.ts"] {
        write(root.path(), name, "const p = '/home/alex/path';");
    }
    let before = fs::read(root.path().join("z.ts")).unwrap();
    let a = cli(root.path(), &["scan", "--format", "json"]);
    let b = cli(root.path(), &["scan", "--format", "json"]);
    assert_eq!(a.stdout, b.stdout);
    assert_eq!(fs::read(root.path().join("z.ts")).unwrap(), before);
    assert_eq!(fs::read_dir(root.path()).unwrap().count(), 3);
}
#[test]
fn rules_explain_init_version_and_bad_paths() {
    let root = TempDir::new().unwrap();
    let rules = cli(root.path(), &["rules"]);
    assert_eq!(String::from_utf8(rules.stdout).unwrap().lines().count(), 4);
    assert_eq!(
        cli(root.path(), &["explain", "P003"]).status.code(),
        Some(0)
    );
    assert_eq!(
        cli(root.path(), &["explain", "P002"]).status.code(),
        Some(2)
    );
    assert_eq!(cli(root.path(), &["--version"]).status.code(), Some(0));
    assert_eq!(cli(root.path(), &["init"]).status.code(), Some(0));
    assert!(Config::load(root.path()).is_ok());
    let before = fs::read(root.path().join("untether.toml")).unwrap();
    assert_eq!(cli(root.path(), &["init"]).status.code(), Some(2));
    assert_eq!(fs::read(root.path().join("untether.toml")).unwrap(), before);
    assert_eq!(
        cli(root.path(), &["scan", "missing"]).status.code(),
        Some(2)
    );
}
#[test]
fn no_color_and_machine_output_have_no_ansi_escapes() {
    let root = TempDir::new().unwrap();
    write(root.path(), "main.ts", "const p = '/home/alex/path';");
    let out = Command::new(env!("CARGO_BIN_EXE_untether"))
        .current_dir(root.path())
        .env("NO_COLOR", "1")
        .args(["scan"])
        .output()
        .unwrap();
    assert!(!out.stdout.contains(&0x1b));
    let out = cli(
        root.path(),
        &["scan", "--color", "always", "--format", "json"],
    );
    assert!(!out.stdout.contains(&0x1b));
    assert!(serde_json::from_slice::<serde_json::Value>(&out.stdout).is_ok());
}
#[test]
fn representative_large_repository() {
    let root = TempDir::new().unwrap();
    for i in 0..1000 {
        write(
            root.path(),
            &format!("src/group{}/file{i}.ts", i % 10),
            "export const path = './data';",
        );
    }
    let report = scan(root.path(), &Config::default()).unwrap();
    assert_eq!(report.files_scanned, 1000);
    assert!(report.findings.is_empty());
    assert!(!report.incomplete);
}
#[cfg(unix)]
#[test]
fn symlink_loops_external_and_broken_links_are_not_followed() {
    use std::os::unix::fs::symlink;
    let root = TempDir::new().unwrap();
    let outside = TempDir::new().unwrap();
    write(outside.path(), "bad.ts", "const p = '/home/alex/path';");
    write(root.path(), "main.ts", "import './External/bad';");
    symlink(outside.path(), root.path().join("External")).unwrap();
    symlink(root.path(), root.path().join("loop")).unwrap();
    symlink(root.path().join("missing"), root.path().join("broken")).unwrap();
    let report = scan(root.path(), &Config::default()).unwrap();
    assert!(report.findings.is_empty());
    assert_eq!(report.files_scanned, 1);
    assert_eq!(report.skipped["symlink"], 3);
}
#[cfg(unix)]
#[test]
fn unreadable_files_make_scans_incomplete() {
    use std::os::unix::fs::PermissionsExt;
    let root = TempDir::new().unwrap();
    write(root.path(), "locked.ts", "const p = '/home/alex/path';");
    let path = root.path().join("locked.ts");
    fs::set_permissions(&path, fs::Permissions::from_mode(0)).unwrap();
    let report = scan(root.path(), &Config::default()).unwrap();
    fs::set_permissions(&path, fs::Permissions::from_mode(0o600)).unwrap();
    assert!(report.incomplete);
    assert!(!report.errors.is_empty());
}

#[cfg(windows)]
#[test]
fn windows_junction_loops_and_external_targets_are_not_followed() {
    let root = TempDir::new().unwrap();
    let outside = TempDir::new().unwrap();
    write(root.path(), "main.ts", "import './External/bad';");
    write(outside.path(), "bad.ts", "const p = '/home/alex/path';");
    for (name, target) in [("External", outside.path()), ("loop", root.path())] {
        let output = Command::new("powershell.exe")
            .args(["-NoLogo", "-NoProfile", "-NonInteractive", "-Command", "$ErrorActionPreference = 'Stop'; New-Item -ItemType Junction -Path $env:UNTETHER_TEST_LINK -Target $env:UNTETHER_TEST_TARGET | Out-Null"])
            .env("UNTETHER_TEST_LINK", root.path().join(name))
            .env("UNTETHER_TEST_TARGET", target)
            .output().unwrap();
        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
    let report = scan(root.path(), &Config::default()).unwrap();
    assert!(report.findings.is_empty());
    assert_eq!(report.files_scanned, 1);
    assert_eq!(report.skipped["symlink"], 2);
    assert!(!report.incomplete);
}

#[test]
fn audit_rejects_malformed_package_dependency_shapes() {
    let root = TempDir::new().unwrap();
    for data in [
        "[]",
        r#"{"dependencies": []}"#,
        r#"{"dependencies": {"x": null}}"#,
    ] {
        write(root.path(), "package.json", data);
        assert!(
            scan(root.path(), &Config::default()).unwrap().incomplete,
            "{data}"
        );
    }
}

#[test]
fn audit_cargo_literal_percent_paths_are_not_urls_or_tool_dependencies() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "Cargo.toml",
        "[dependencies]\nx = {path = '%2e%2e/internal'}\n[custom-tool.dependencies]\ny = {path = '../not-a-cargo-dependency'}\n",
    );
    assert!(only(root.path(), "P009").is_empty());
}

#[test]
fn audit_imports_with_dotted_directories_and_from_bindings() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "main.ts",
        "import './lib.v1';\nimport { from as renamed } from './Utils';\n",
    );
    write(root.path(), "Lib.v1/index.ts", "");
    write(root.path(), "utils.ts", "");
    assert_eq!(only(root.path(), "P003").len(), 2);
}

#[test]
fn audit_resolution_prefers_a_valid_exact_candidate() {
    let root = TempDir::new().unwrap();
    write(root.path(), "main.ts", "import './utils';");
    write(root.path(), "Utils.ts", "");
    write(root.path(), "utils.js", "");
    assert!(only(root.path(), "P003").is_empty());
}

#[test]
fn audit_uppercase_environment_names_are_excluded() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        ".ENV.LOCAL.json",
        r#"{"secret":"/home/alex/secret"}"#,
    );
    let report = scan(root.path(), &Config::default()).unwrap();
    assert_eq!(report.files_scanned, 0);
    assert!(report.findings.is_empty());
}

#[test]
fn audit_requirements_compact_urls_and_home_dependencies() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "requirements.txt",
        "pkg@file:///home/alex/pkg\n-e ~/other\n",
    );
    assert_eq!(only(root.path(), "P009").len(), 2);
}

#[test]
fn audit_dependency_locations_point_to_values_not_earlier_examples() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        "package.json",
        "{\n\"example\":\"file:../outside\",\n\"dependencies\":{\"a\":\"file:../outside\",\"b\":\"file:../outside\"}\n}",
    );
    let found = only(root.path(), "P009");
    assert_eq!(found.len(), 2);
    assert!(found.iter().all(|f| f.line == 3));
    assert_ne!(found[0].column, found[1].column);
}

#[test]
fn audit_oversized_ignore_files_do_not_silently_hide_source() {
    let root = TempDir::new().unwrap();
    write(
        root.path(),
        ".gitignore",
        format!("#{}\nmain.ts\n", "x".repeat(1_048_576)),
    );
    write(root.path(), "main.ts", "const p = '/home/alex/data';");
    let report = scan(root.path(), &Config::default()).unwrap();
    assert!(report.incomplete);
    assert_eq!(report.findings.len(), 1);
}

#[test]
fn audit_literal_configuration_backslashes_and_dependency_spans() {
    let root = TempDir::new().unwrap();
    write(root.path(), "config.toml", "path = 'C:\\Users\\alex\\'\n");
    write(root.path(), "config.yml", "path: 'C:\\Users\\alex\\'\n");
    assert_eq!(only(root.path(), "P001").len(), 2);
    write(
        root.path(),
        "Cargo.toml",
        "# '../outside'\n[dependencies]\na = {path = '../outside'}\nb = {path = '../outside'}\n",
    );
    let found = only(root.path(), "P009");
    assert_eq!(found.len(), 2);
    assert_eq!((found[0].line, found[1].line), (3, 4));
    write(
        root.path(),
        "requirements.txt",
        "# ../other\n-e ../other\n-e ../other\n",
    );
    let found = only(root.path(), "P009");
    let requirements: Vec<_> = found
        .iter()
        .filter(|f| f.path == "requirements.txt")
        .collect();
    assert_eq!((requirements[0].line, requirements[1].line), (2, 3));
}

#[test]
fn audit_nested_ignores_preserve_precedence_and_anchoring() {
    let root = TempDir::new().unwrap();
    write(root.path(), ".gitignore", "*.ts\n!src/\n");
    write(root.path(), ".ignore", "src/protected.ts\n");
    write(root.path(), "src/.gitignore", "!*.ts\n");
    write(root.path(), "src/.ignore", "/anchored.ts\n");
    for path in [
        "root.ts",
        "src/protected.ts",
        "src/anchored.ts",
        "src/main.ts",
        "src/deeper/anchored.ts",
    ] {
        write(root.path(), path, "const p = '/home/alex/data';");
    }
    let found = only(root.path(), "P001");
    assert_eq!(
        found.iter().map(|f| f.path.as_str()).collect::<Vec<_>>(),
        ["src/deeper/anchored.ts", "src/main.ts"]
    );
}

#[test]
fn audit_library_config_validation_and_invalid_ignore_utf8() {
    let root = TempDir::new().unwrap();
    let mut config = Config::default();
    config.scan.targets.clear();
    assert!(scan(root.path(), &config).is_err());
    write(root.path(), ".ignore", [0xff]);
    assert!(scan(root.path(), &Config::default()).unwrap().incomplete);
}

#[test]
fn audit_filename_sarif_has_no_fictitious_text_region() {
    let root = TempDir::new().unwrap();
    write(root.path(), "main.ts", "const p = '/home/alex/data';");
    let mut report = scan(root.path(), &Config::default()).unwrap();
    report.findings[0].rule_id = "P007".into();
    report.findings[0].path = "odd name/NUL".into();
    let sarif = untether::output::sarif(&report);
    let physical = &sarif["runs"][0]["results"][0]["locations"][0]["physicalLocation"];
    assert!(physical.get("region").is_none());
    assert_eq!(physical["artifactLocation"]["uri"], "odd%20name/NUL");
}

#[cfg(unix)]
#[test]
fn audit_ignore_symlinks_are_not_read() {
    let root = TempDir::new().unwrap();
    let outside = TempDir::new().unwrap();
    write(outside.path(), "ignore", "main.ts\n");
    std::os::unix::fs::symlink(
        outside.path().join("ignore"),
        root.path().join(".gitignore"),
    )
    .unwrap();
    write(root.path(), "main.ts", "const p = '/home/alex/data';");
    let report = scan(root.path(), &Config::default()).unwrap();
    assert!(report.incomplete);
    assert_eq!(report.findings.len(), 1);
}

#[cfg(unix)]
#[test]
fn audit_unix_backslashes_are_filename_characters_in_reports() {
    let root = TempDir::new().unwrap();
    write(root.path(), "odd\\name.ts", "const p = '/home/alex/data';");
    let found = only(root.path(), "P001");
    assert_eq!(found[0].path, "odd\\name.ts");
}
