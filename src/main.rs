use clap::{Parser, Subcommand, ValueEnum};
use std::{
    io::{self, IsTerminal, Write},
    path::PathBuf,
    process::ExitCode,
};
use untether::{
    config::Config,
    diagnostics::{Severity, Target, safe},
    output,
    scanner::{self, RULES},
};

#[derive(Parser)]
#[command(version, about = "Find machine-specific assumptions in source code", long_about = None)]
struct Cli {
    #[command(subcommand)]
    command: Option<Command>,
    #[arg(short, long, global = true)]
    quiet: bool,
    #[arg(short, long, global = true, conflicts_with = "quiet")]
    verbose: bool,
    #[arg(long, global = true, value_enum, default_value = "auto")]
    color: Color,
}
#[derive(Clone, Copy, ValueEnum)]
enum Color {
    Auto,
    Always,
    Never,
}
#[derive(Clone, Copy, ValueEnum)]
enum Format {
    Human,
    Json,
    Sarif,
}
#[derive(Clone, Copy, ValueEnum)]
enum TargetArg {
    All,
    Linux,
    Windows,
    Macos,
}
#[derive(Subcommand)]
enum Command {
    /// Scan a repository without executing or modifying its code
    Scan {
        #[arg(default_value = ".")]
        path: PathBuf,
        #[arg(long, value_enum)]
        target: Option<TargetArg>,
        #[arg(long, value_enum, default_value = "human")]
        format: Format,
        #[arg(long, value_enum, default_value = "warning")]
        fail_on: Severity,
        #[arg(long)]
        max_file_size: Option<u64>,
        #[arg(long)]
        exclude: Vec<String>,
        /// Include generated directories and fixtures (secret files remain excluded)
        #[arg(long)]
        no_default_excludes: bool,
    },
    /// List implemented rules
    Rules,
    /// Explain an implemented rule and its limitations
    Explain { rule: String },
    /// Create optional configuration without overwriting an existing file
    Init {
        #[arg(default_value = ".")]
        path: PathBuf,
    },
}

fn main() -> ExitCode {
    match run(Cli::parse()) {
        Ok(code) => ExitCode::from(code),
        Err(e)
            if e.downcast_ref::<io::Error>()
                .is_some_and(|e| e.kind() == io::ErrorKind::BrokenPipe) =>
        {
            ExitCode::SUCCESS
        }
        Err(e) => {
            eprintln!("untether: {}", safe(&e.to_string()));
            ExitCode::from(2)
        }
    }
}
fn run(cli: Cli) -> Result<u8, Box<dyn std::error::Error>> {
    let choice = match cli.color {
        Color::Auto => anstream::ColorChoice::Auto,
        Color::Always => anstream::ColorChoice::Always,
        Color::Never => anstream::ColorChoice::Never,
    };
    let color = match cli.color {
        Color::Auto => io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none(),
        Color::Always => true,
        Color::Never => false,
    };
    let mut out = anstream::AutoStream::new(io::stdout(), choice);
    let command = cli.command.unwrap_or(Command::Scan {
        path: ".".into(),
        target: None,
        format: Format::Human,
        fail_on: Severity::Warning,
        max_file_size: None,
        exclude: vec![],
        no_default_excludes: false,
    });
    match command {
        Command::Rules => {
            for rule in RULES {
                writeln!(out, "{}  {}", rule.id, rule.title)?;
            }
        }
        Command::Explain { rule: id } => {
            let rule = RULES
                .iter()
                .find(|r| r.id == id.to_ascii_uppercase())
                .ok_or_else(|| format!("unknown or deferred rule: {id}"))?;
            writeln!(
                out,
                "{} — {}\n\n{}\n\nFix: {}\nSeverity: {:?}; confidence: {}\nTargets: {:?}\nSupported: {}\nLimitations: {}",
                rule.id,
                rule.title,
                rule.description,
                rule.remediation,
                rule.severity,
                rule.confidence,
                rule.targets,
                rule.support,
                rule.limitations
            )?;
        }
        Command::Init { path } => {
            let path = path.join("untether.toml");
            let mut file = std::fs::OpenOptions::new()
                .write(true)
                .create_new(true)
                .open(&path)?;
            file.write_all(include_bytes!("../examples/untether.toml"))?;
            if !cli.quiet {
                writeln!(out, "Created {}", safe(&path.to_string_lossy()))?;
            }
        }
        Command::Scan {
            path,
            target,
            format,
            fail_on,
            max_file_size,
            exclude,
            no_default_excludes,
        } => {
            let mut config = Config::load(&path)?;
            if let Some(target) = target {
                config.scan.targets = match target {
                    TargetArg::All => Target::ALL.to_vec(),
                    TargetArg::Linux => vec![Target::Linux],
                    TargetArg::Windows => vec![Target::Windows],
                    TargetArg::Macos => vec![Target::Macos],
                };
            }
            if let Some(limit) = max_file_size {
                if limit == 0 {
                    return Err("max-file-size must be positive".into());
                }
                config.scan.max_file_size = limit;
            }
            config.scan.exclude.extend(exclude);
            if no_default_excludes {
                config.scan.default_excludes = false;
            }
            let report = scanner::scan(&path, &config)?;
            match format {
                Format::Human => output::human(&report, &mut out, cli.quiet, color)?,
                Format::Json => {
                    serde_json::to_writer_pretty(&mut out, &report)?;
                    writeln!(out)?;
                }
                Format::Sarif => {
                    serde_json::to_writer_pretty(&mut out, &output::sarif(&report))?;
                    writeln!(out)?;
                }
            }
            for error in &report.errors {
                eprintln!("untether: {}", safe(error));
            }
            if cli.verbose {
                eprintln!(
                    "Targets: {:?}; skipped: {:?}; incomplete: {}",
                    config.scan.targets, report.skipped, report.incomplete
                );
            }
            out.flush()?;
            return Ok(if report.incomplete {
                2
            } else if report.findings.iter().any(|f| f.severity >= fail_on) {
                1
            } else {
                0
            });
        }
    }
    out.flush()?;
    Ok(0)
}
