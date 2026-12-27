//! What:
//! Decides whether a build needs `--runtime` naming the stand-in program that starts each build step,
//! and where that global option goes in the argument list.
//! Why:
//! A shell with stand-ins of `secret-store` sets `SECRET_SHELL`,
//! and its installation puts `/usr/local/lib/secret-store/crun-for-a-step-of-a-build` there.
//! A build whose steps do not start through that program gets the real secrets and reaches no website,
//! so only a build in such a terminal,
//! with that file present,
//! no runtime named and a network not `none`,
//! gains the option before its command word.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runtimeInsertionIndex(words: string[], scanned: ScannedCommand, secretShell: boolean, runtimePath: string): number | undefined
//! ```

/// Import the borrowed path type.
use std::path::Path;

/// Import the build option scanner.
use crate::podman_option_scans::{
    BuildScan,
    scan_build,
};
/// Import the command kinds and the scan result.
use crate::podman_words::{
    CommandKind,
    ScannedCommand,
};

/// What:
/// `pub fn runtime_insertion_index(words: &[&str], scanned: &ScannedCommand, secret_shell: bool, runtime_path: &Path) -> Option<usize>`
/// answers the index before the command word where `--runtime <path>` is inserted,
/// or `None` when the build stays unchanged.
/// Why:
/// The option is global,
/// so it stands after every global option before the command and before `build`,
/// `image build` or `buildx build` itself;
/// the caller builds the new argument list from this index.
pub fn runtime_insertion_index(
    words: &[&str],
    scanned: &ScannedCommand,
    secret_shell: bool,
    runtime_path: &Path,
) -> Option<usize> {
    if scanned.kind != CommandKind::Build
        || !secret_shell
        || !runtime_path.is_file()
        || scanned.saw_runtime_before_command
    {
        return None;
    }
    let scan: BuildScan = scan_build(words, scanned.options_start)?;
    if scan.saw_help || scan.saw_runtime || scan.saw_network_none {
        return None;
    }
    return scanned.command_word_indices.first().copied();
}
