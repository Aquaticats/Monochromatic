//! Write each `uses/` link the folder rule's allow list names and delete its line.
//!
//! This is the Rust replacement for `bin/native-write-uses-links.ts`.
//! A dry run is the default and `--write` writes the links and removes their lines.

/// Gives this test binary an empty home before main.
#[cfg(test)]
use monochromatic_empty_home as _;

/// Import clap's argument parsing derive.
use clap::Parser;
/// Import the module that writes the links and prints the report.
use git_policy_cli_container_tests::source_groups_write_uses_links::{
    PROGRAM_NAME,
    report_lines,
    write_uses_links,
};
/// Import paths for the crate root and list.
use std::path::{
    Path,
    PathBuf,
};
/// Import the process exit status.
use std::process::ExitCode;

/// The command line arguments this tool reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// parseArgs({ options: { 'crate-root': { type: 'string', default: defaultCrateRoot }, 'allow-list': { type: 'string' }, write: { type: 'boolean', default: false } }, allowPositionals: false });
/// ```
#[derive(Debug, Parser)]
#[command(disable_version_flag = true)]
struct Arguments {
    /// The crate root whose allow list this run reads.
    #[arg(long)]
    crate_root: Option<PathBuf>,
    /// The allow list a caller names,
    /// when it is not the crate's own.
    #[arg(long)]
    allow_list: Option<PathBuf>,
    /// Whether this run writes the links and deletes their lines.
    #[arg(long)]
    write: bool,
}

/// Build the default crate root beside the package.
fn default_crate_root() -> PathBuf {
    let manifest: &Path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    return manifest.join("../cli");
}

/// Run the command and print what it answered.
fn main() -> ExitCode {
    let arguments: Arguments = Arguments::parse();
    // The crate root this run reads.
    let crate_root: PathBuf = match arguments.crate_root {
        Some(named) => named,
        None => default_crate_root(),
    };
    // A dry run is the default, so `--write` turns writing on.
    let dry_run: bool = !arguments.write;
    match write_uses_links(&crate_root, arguments.allow_list.as_deref(), dry_run) {
        Ok(report) => {
            for line in report_lines(&report) {
                println!("{line}");
            }
            return ExitCode::from(report.exit_code);
        }
        Err(error) => {
            eprintln!("{PROGRAM_NAME}: {error}");
            return ExitCode::from(1);
        }
    }
}
