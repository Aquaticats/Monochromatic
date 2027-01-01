//! The crates the recorded captures were made with,
//! declared in a made-up repository's manifests.
//!
//! The snapshot reads its crates from the manifests.
//! A replay of a recorded run therefore hands the recorded list in as the wrapper's path dependencies,
//! and takes the added lines out again before comparing what was copied with the record.

use git_policy_cli_container_tests::fuzz_options_snapshot::CRATE_ENTRIES;
use std::fs;
use std::path::Path;

/// The line the added part of a made-up manifest starts with.
pub const FIRST_ADDED_LINE: &str = "# recorded crates of this replay\n";

/// Put in front of a line of a made-up manifest that is not TOML,
/// so the parser reads past it.
pub const HIDDEN_LINE: &str = "#~ ";

/// Add every recorded crate to the made-up wrapper manifest as a path dependency.
/// The names are numbered with leading zeros,
/// so reading them in name order gives the recorded order.
/// A stand-in manifest that is only a line of prose is kept as a comment.
pub fn declare_recorded_crates(package_root: &Path) {
    let manifest: std::path::PathBuf = package_root.join("git-policy/cli/Cargo.toml");
    let written: String = fs::read_to_string(&manifest).expect("made-up wrapper manifest reads");
    let mut text: String = if toml::from_str::<toml::Table>(&written).is_ok() {
        written
    } else {
        written
            .split_inclusive('\n')
            .map(|line| return format!("{HIDDEN_LINE}{line}"))
            .collect()
    };
    if !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str(FIRST_ADDED_LINE);
    for (index, row) in CRATE_ENTRIES.iter().enumerate().skip(1) {
        text.push_str(&format!(
            "[target.'cfg(unix)'.dependencies.recorded-{index:02}]\npath = \"../../{}\"\n",
            row.crate_folder
        ));
    }
    fs::write(&manifest, text).expect("made-up wrapper manifest is written");
}
