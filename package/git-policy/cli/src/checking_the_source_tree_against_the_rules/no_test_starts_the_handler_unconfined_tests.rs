//! What:
//!  Refuse a test-only source that starts the ZFS root handler from its installed path with `Command::new`
//!  instead of the one helper that puts it under the guest's `zed` AppArmor profile.
//! Why:
//!  A place that starts the handler outside the profile is a hole in the ZFS suite:
//!  a release that needs a new
//!  AppArmor right would pass there and then fail on the workstation
//!  (`doc/troubleshooting/git-worktree-add-makes-a-plain-checkout-because-apparmor-stops-the-root-helper.md`).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! for (const line of codeLines) expect(line).not.toMatch(/Command::new\((binary|first_link|installed_name)/);
//! ```

use super::blocking_code_off_the_runtime_tests::read_the_code_of;
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::tree::classified_sources;
use crate::checking_the_source_tree_against_the_rules::source_scan_tests::{
    real_roots,
    source_root,
};

/// The start forms that bypass the one helper `support_installed_name::{handler_command, handler_words,
/// installed_handler_command}`.
const DIRECT_HANDLER_STARTS: &[&str] = &[
    "Command::new(binary",
    "Command::new(first_link",
    "Command::new(second_link",
    "Command::new(replaced_binary",
    "Command::new(killed_binary",
    "Command::new(crate::support_installed_name::installed_name",
    "Command::new(super::support_installed_name::installed_name",
    "Command::new(installed_name",
];

/// Files whose `Command::new(binary)` starts something other than the root handler.
const STAYS: &[(&str, &str)] = &[
    (
        "making_and_mounting_a_worktree_clone/the_account_companion_of_the_zfs_add/companion_cost_measurement_tests.rs",
        "time_an_add starts the built wrapper's git, not the root handler",
    ),
    (
        "the_fixtures_and_controls_a_test_of_the_built_program_uses/binary_mount_git_worktree_clone_datasets_tests.rs",
        "reported and started run the released executable for its version text, not the root handler",
    ),
];

/// What:
///  Every line of `text` that starts the handler directly,
///  with its number.
fn direct_starts_in(text: &str) -> Vec<(usize, String)> {
    let Ok(read) = read_the_code_of(text) else {
        return Vec::new();
    };
    let mut found: Vec<(usize, String)> = Vec::new();
    for (index, line) in read.masked.iter().enumerate() {
        if DIRECT_HANDLER_STARTS
            .iter()
            .any(|form| return line.contains(form))
        {
            found.push((index + 1, line.trim().to_owned()));
        }
    }
    return found;
}

/// Every finding in the crate's test-only sources.
fn findings() -> Vec<String> {
    let classified = classified_sources(source_root().as_path(), real_roots().as_slice())
        .expect("the module tree of this crate");
    let mut found: Vec<String> = Vec::new();
    for file in classified {
        if !file.test_only {
            continue;
        }
        if STAYS
            .iter()
            .any(|(named, _)| return *named == file.path)
        {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(source_root().join(file.path.as_str())) else {
            continue;
        };
        for (line, code) in direct_starts_in(text.as_str()) {
            found.push(format!("{}:{line}: {code}", file.path));
        }
    }
    return found;
}

/// No test-only source starts the root handler without the one helper that confines it to the zed profile.
#[test]
fn no_test_starts_the_root_handler_directly() {
    let found: Vec<String> = findings();
    assert!(
        found.is_empty(),
        "start the root handler through support_installed_name::handler_command, handler_words or \
         installed_handler_command so the guest's zed AppArmor profile applies:\n{}",
        found.join("\n")
    );
}

/// The scan fires on a planted start and ignores a comment that names one.
#[test]
fn the_scan_finds_a_planted_direct_start() {
    let text: &str = "// Command::new(binary)\nlet mut command: Command = Command::new(binary);\n";
    let found: Vec<(usize, String)> = direct_starts_in(text);
    assert_eq!(found.len(), 1, "a planted direct start is found: {found:?}");
    assert_eq!(found[0].0, 2);
}

/// Every exempt file is still a source of this crate,
/// so the list shrinks when a file moves.
#[test]
fn every_exempt_file_is_a_source_of_this_crate() {
    let classified = classified_sources(source_root().as_path(), real_roots().as_slice())
        .expect("the module tree of this crate");
    let stale: Vec<String> = STAYS
        .iter()
        .filter(|(named, _)| {
            return !classified.iter().any(|file| return file.path == *named);
        })
        .map(|(named, why)| return format!("{named}: {why}"))
        .collect();
    assert!(stale.is_empty(), "these entries name no source of this crate, so remove them:\n{}", stale.join("\n"));
}
