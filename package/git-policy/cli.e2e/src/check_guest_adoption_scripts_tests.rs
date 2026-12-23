//! Controls for the pure holder-scan and snapdir guest script builders.

use super::*;
use crate::check_guest_adoption_backend::AdoptionGuestTarget;
use crate::check_guest_adoption_fixture::{
    EXPECTED_SCAN_MARKERS,
    EXPECTED_SCAN_MEASUREMENTS,
};
use git_policy_cli_container_tests::guest_options_backend_resolution::resolve_guest_backend;
use git_policy_cli_container_tests::guest_script_arm_log::holds_line_starting_with;
use serde::Deserialize;

/// The committed scripts capture,
/// baked into the test binary.
const SCRIPTS_JSON: &str = include_str!("../fixtures/guest-adoption/scripts.json");

/// One captured holder-scan script.
#[derive(Deserialize)]
struct HolderScript {
    /// Guest name.
    guest_name: String,
    /// Log name.
    log: String,
    /// Backend kind word.
    backend: String,
    /// Exact script text.
    script: String,
}

/// The captured scripts document.
#[derive(Deserialize)]
struct ScriptsDocument {
    /// Holder-scan cases.
    holder_scan_scripts: Vec<HolderScript>,
    /// Exact snapdir script text.
    snapdir_script: String,
}

/// Build the libvirt backend words for one script call.
fn libvirt_target() -> AdoptionGuestTarget {
    let backend = resolve_guest_backend(Some("libvirt"), None)
        .expect("libvirt backend resolves");
    return AdoptionGuestTarget::from_backend(backend, "");
}

/// The holder-scan script lines for the fixed unit guest.
fn holder_lines() -> Vec<String> {
    let target = libvirt_target();
    let chosen = GuestChosen {
        name: String::from("issue-6615-unit"),
        log_dir: String::from("target/holder-scan-script-fixture-logs"),
    };
    return holder_scan_script(&chosen, "holder-scan-arm.log", &target.words)
        .split('\n')
        .map(|line| return line.to_owned())
        .collect();
}

/// The text between one line's opening and closing delimiter.
fn pattern_between(
    line: &str,
    opens_with: &str,
    closes_with: &str,
) -> String {
    let start: usize = line
        .find(opens_with)
        .unwrap_or_else(|| panic!("line opens pattern: {line}"))
        + opens_with.len();
    let rest: &str = &line[start..];
    let end: usize = rest
        .find(closes_with)
        .unwrap_or_else(|| panic!("line closes pattern: {line}"));
    return rest[..end].to_owned();
}

#[test]
fn script_builders_match_captured_scripts() {
    let captured: ScriptsDocument =
        serde_json::from_str(SCRIPTS_JSON).expect("scripts capture parses");
    for entry in &captured.holder_scan_scripts {
        let backend = resolve_guest_backend(Some(entry.backend.as_str()), None)
            .expect("recorded backend resolves");
        let target = AdoptionGuestTarget::from_backend(backend, "");
        let chosen = GuestChosen {
            name: entry.guest_name.clone(),
            log_dir: String::from("logs"),
        };
        let actual = holder_scan_script(&chosen, entry.log.as_str(), &target.words);
        assert_eq!(actual, entry.script);
    }
    assert_eq!(snapdir_script(), captured.snapdir_script);
}

#[test]
fn holder_scan_script_unmounts_before_removing_and_refuses_skip_lines() {
    let lines = holder_lines();
    let remove_line = format!("rm --recursive --force {SCAN_CHECKOUT}");
    let remove: usize = lines
        .iter()
        .position(|line| return line == &remove_line)
        .expect("the script removes its checkout");
    let under: usize = lines
        .iter()
        .position(|line| return line.contains("findmnt") && line.contains(SCAN_CHECKOUT))
        .expect("the script unmounts under its checkout");
    assert!(under < remove);
    let checkout: usize = lines
        .iter()
        .position(|line| {
            return line.starts_with("umount ") && line.contains(SCAN_CHECKOUT);
        })
        .expect("the script unmounts its checkout");
    assert!(checkout < remove);
    let skip_line: usize = lines
        .iter()
        .position(|line| return line.contains("grep --quiet '^SKIP '"))
        .expect("the script refuses a skip line");
    let pattern: String = pattern_between(lines[skip_line].as_str(), "grep --quiet '", "'");
    assert_eq!(pattern, "^SKIP ");
    let skip_text = "SKIP clone_holder_scan::holder_scan_guest: CLI_GIT_ZFS_SCAN_GUEST is unset, so this arm runs only in the throwaway mvm guest";
    assert!(holds_line_starting_with(&format!("{skip_text}\n"), "SKIP "));
    assert!(holds_line_starting_with("SKIPPED the arm did not run\n", "SKIP ") == false);
    let marker_text = format!("{}\n", EXPECTED_SCAN_MARKERS.join("\n"));
    assert!(holds_line_starting_with(marker_text.as_str(), "SKIP ") == false);
    // Check the measurement lines a performed arm also prints.
    // Why: The skip guard must refuse only a skipped log, never a performed one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(grepFinds({ pattern, log: expectedScanMeasurements.join('\n') })).toBe(false);
    // ```
    let measurement_text = format!("{}\n", EXPECTED_SCAN_MEASUREMENTS.join("\n"));
    assert!(holds_line_starting_with(measurement_text.as_str(), "SKIP ") == false);
    let mut performed_lines: Vec<&str> = EXPECTED_SCAN_MARKERS.to_vec();
    performed_lines.extend_from_slice(EXPECTED_SCAN_MEASUREMENTS);
    let performed_text = format!("{}\n", performed_lines.join("\n"));
    assert!(holds_line_starting_with(performed_text.as_str(), "SKIP ") == false);
    let first_marker: &str = EXPECTED_SCAN_MARKERS[0];
    let marker_line: usize = lines
        .iter()
        .position(|line| return line.contains(first_marker))
        .expect("the script greps the first marker");
    assert!(skip_line < marker_line);
    let expected_prefix = format!("export {SCAN_GUEST_VARIABLE}=issue-6615-unit");
    assert!(lines.iter().any(|line| return line == &expected_prefix));
    let expected_cd = format!("cd {CRATE_DIRECTORY}/package/git-policy/cli");
    assert!(lines.iter().any(|line| return line == &expected_cd));
}

#[test]
fn snapdir_script_greps_only_the_zfs_directory() {
    let script = snapdir_script();
    let line = script
        .split('\n')
        .find(|line| {
            return line.contains("snapdir-list.log") && line.contains("grep --quiet \"");
        })
        .expect("the script greps the checkout listing");
    let pattern = pattern_between(line, "grep --quiet \"", "\"");
    assert_eq!(pattern, "^\\.zfs$");
    assert!(pattern.contains("\\."));
}
