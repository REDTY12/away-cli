use crate::{
    diagnostics::{Report, Severity, safe},
    scanner::RULES,
};
use serde_json::{Value, json};
use std::io::{self, Write};

pub fn human(report: &Report, writer: &mut impl Write, quiet: bool, color: bool) -> io::Result<()> {
    for f in &report.findings {
        let label = match f.severity {
            Severity::Error => "error",
            Severity::Warning => "warning",
            Severity::Info => "info",
        };
        if color {
            write!(
                writer,
                "\x1b[{}m",
                if f.severity == Severity::Error {
                    "31"
                } else {
                    "33"
                }
            )?;
        }
        write!(writer, "{} {label}: {}", f.rule_id, f.title)?;
        if color {
            write!(writer, "\x1b[0m")?;
        }
        writeln!(
            writer,
            "\n  {}:{}:{}\n  {}\n  Fix: {}\n",
            safe(&f.path),
            f.line,
            f.column,
            safe(&f.evidence),
            f.remediation
        )?;
    }
    if !quiet {
        writeln!(
            writer,
            "{} files scanned; {} potential portability issues.{}",
            report.files_scanned,
            report.findings.len(),
            if report.incomplete {
                " Scan incomplete."
            } else {
                ""
            }
        )?;
        if !report.skipped.is_empty() {
            writeln!(writer, "Skipped: {:?}", report.skipped)?;
        }
    }
    Ok(())
}

pub fn sarif(report: &Report) -> Value {
    let rules: Vec<_> = RULES
        .iter()
        .map(|r| {
            json!({
                "id": r.id,
                "shortDescription": { "text": r.title },
                "fullDescription": { "text": r.description },
                "help": { "text": format!("{} Limitations: {}", r.remediation, r.limitations) },
                "defaultConfiguration": { "level": level(r.severity) }
            })
        })
        .collect();
    let results: Vec<_> = report.findings.iter().map(|f| {
        let mut physical = json!({ "artifactLocation": { "uri": uri(&f.path), "uriBaseId": "%SRCROOT%" } });
        if f.rule_id != "P007" {
            physical["region"] = json!({ "startLine": f.line, "startColumn": f.column, "endLine": f.end_line, "endColumn": f.end_column });
        }
        json!({
        "ruleId": f.rule_id,
        "level": level(f.severity),
        "message": { "text": format!("{} {} {}", f.description, f.evidence, f.remediation) },
        "locations": [{ "physicalLocation": physical }],
        "properties": { "confidence": f.confidence, "targets": f.targets }
    })}).collect();
    json!({
        "$schema": "https://json.schemastore.org/sarif-2.1.0.json",
        "version": "2.1.0",
        "runs": [{
            "tool": { "driver": { "name": "untether", "version": env!("CARGO_PKG_VERSION"), "rules": rules } },
            "columnKind": "unicodeCodePoints",
            "results": results,
            "invocations": [{ "executionSuccessful": !report.incomplete,
                "toolExecutionNotifications": report.errors.iter().map(|e| json!({"level": "error", "message": { "text": e }})).collect::<Vec<_>>()
            }],
            "properties": { "filesScanned": report.files_scanned, "skipped": report.skipped, "incomplete": report.incomplete }
        }]
    })
}
fn level(severity: Severity) -> &'static str {
    match severity {
        Severity::Error => "error",
        Severity::Warning => "warning",
        Severity::Info => "note",
    }
}
fn uri(path: &str) -> String {
    let mut result = String::new();
    for byte in path.bytes() {
        if byte.is_ascii_alphanumeric() || b"/-._~".contains(&byte) {
            result.push(byte as char);
        } else {
            result.push_str(&format!("%{byte:02X}"));
        }
    }
    result
}
