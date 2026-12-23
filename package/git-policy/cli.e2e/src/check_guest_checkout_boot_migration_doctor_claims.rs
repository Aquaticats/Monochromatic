//! What:
//!  The doctor report's claim commands and reading markers.
//! Why:
//!  The reading judges the section marker,
//!  check lines,
//!  boot setup,
//!  boot protection,
//!  checkout dataset and exit status in one order.

use crate::check_guest_checkout_boot_constants::{
    INSTALLED_PROGRAM,
    MIGRATION_CHECKOUT,
    MIGRATION_CHECKOUT_DATASET,
};

/// The reading marker every claim line starts with.
pub const READING_MARKER: &str = "STEP19-MIGRATION-DOCTOR";

/// The wrapper folder the report is started through.
pub const THE_WRAPPER_FOLDER: &str = "/usr/local/libexec/the-migrations-report";

/// The wrapper path inside that folder.
pub const THE_WRAPPER_PATH: &str = "/usr/local/libexec/the-migrations-report/git";

/// One planted fault and the commands that put it in place and back.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlantedFault {
    /// The word the driver environment names.
    pub name: String,
    /// The commands that plant the fault.
    pub plant: Vec<String>,
    /// The commands that restore the machine.
    pub put_back: Vec<String>,
}

const THE_SECTIONS_FIRST_WORDS: &str = "doctor: zfs route: the checks below were answered";
const THE_REFUSALS_WORDS: &str = "no check could be answered";
const THE_BOOT_SETUP_PASS_WORDS: [&str; 5] = [
    "Wants=",
    "TimeoutStartSec=",
    "TimeoutStopSec=",
    "stand unchanged",
    "dataset(s) under the checkout",
];
/// The checks that print one line each,
/// in the order the doctor prints them.
/// `slot-identity` is not among them:
/// it prints a line for each worktree the store has a record of.
const THE_CHECKS: [&str; 33] = [
    "device",
    "abi",
    "pool",
    "checkout-dataset",
    "checkout-snapdir",
    "container-dataset",
    "container-snapdir",
    "key",
    "clone-properties",
    "checkout-mount",
    "checkout-propagation",
    "nested-reachability",
    "parent-identity",
    "store-entries",
    "staging-forms",
    "unknown-dot-entry",
    "delegation",
    "handler-installation",
    "root-modes",
    "handler-configuration",
    "handler-folders",
    "zed-wiring",
    "readiness",
    "unresolved-requests",
    "staging-folder",
    "staging-bind-propagation",
    "staging-claims",
    "cancel-command",
    "boot-protection",
    "service-unit",
    "checkout-record",
    "backup-coverage",
    "sanoid",
];

fn section_claims() -> Vec<String> {
    return vec![
        format!("if test \"$(grep --count --fixed-strings '{THE_SECTIONS_FIRST_WORDS}' \"$report\" || true)\" != 1; then"),
        format!("  red '{READING_MARKER} section=RED-the-sections-first-line-does-not-stand-once'"),
        String::from("fi"),
        format!("if test \"$(grep --count --fixed-strings '{THE_REFUSALS_WORDS}' \"$report\" || true)\" != 0; then"),
        format!("  red '{READING_MARKER} section=RED-the-report-says-no-check-could-be-answered'"),
        String::from("fi"),
        format!("echo '{READING_MARKER} section=stands-under-the-marker'"),
    ];
}

fn check_line_claims() -> Vec<String> {
    let count: String = THE_CHECKS.len().to_string();
    let names_in_order: String = THE_CHECKS.join(" ");
    return vec![
        String::from("check_lines=$(grep '^zfs: ' \"$report\" | grep --count --invert-match '^zfs: slot-identity: ' || true)"),
        String::from("names=$(sed --quiet --regexp-extended 's/^zfs: ([a-z0-9-]+): (pass|finding|unknown): .*$/\\1/p' \"$report\" | grep --invert-match --line-regexp slot-identity || true)"),
        String::from("shaped=$(printf '%s' \"$names\" | grep --count '' || true)"),
        String::from("printed=$(printf '%s\\n' \"$names\" | paste --serial --delimiters=' ')"),
        format!("if test \"$check_lines\" != \"{count}\"; then"),
        format!("  red \"{READING_MARKER} one-line-per-check=RED check-lines=$check_lines expected={count}\""),
        String::from("fi"),
        String::from("if test \"$shaped\" != \"$check_lines\"; then"),
        format!("  red \"{READING_MARKER} one-line-per-check=RED check-lines=$check_lines shaped-lines=$shaped\""),
        String::from("fi"),
        format!("if test \"$printed\" != \"{names_in_order}\"; then"),
        format!("  red \"{READING_MARKER} one-line-per-check=RED order-or-name printed=$printed\""),
        String::from("fi"),
        format!("echo \"{READING_MARKER} one-line-per-check=$check_lines\""),
        format!("sed --quiet --regexp-extended 's/^zfs: ([a-z0-9-]+): (finding|unknown): (.*)$/{READING_MARKER} not-a-pass check=\\1 state=\\2 words=\\3/p' \"$report\""),
    ];
}

fn boot_setup_claims() -> Vec<String> {
    let pattern: String = format!("*'{}'*", THE_BOOT_SETUP_PASS_WORDS.join("'*'"));
    return vec![
        String::from("boot_line=$(grep --max-count=1 '^zfs: service-unit: ' \"$report\" || true)"),
        String::from("boot_state=$(printf '%s\\n' \"$boot_line\" | sed --quiet --regexp-extended 's/^zfs: service-unit: (pass|finding|unknown): .*$/\\1/p')"),
        String::from("case \"$boot_state\" in"),
        String::from("  pass)"),
        String::from("    case \"$boot_line\" in"),
        format!("      {pattern}) echo '{READING_MARKER} boot-setup-line=names-provider-bounds-files-and-datasets' ;;"),
        format!("      *) red '{READING_MARKER} boot-setup-line=RED-its-pass-names-no-provider-bounds-file-or-dataset' ;;"),
        String::from("    esac ;;"),
        format!("  finding) red \"{READING_MARKER} boot-setup-line=RED-a-finding-where-the-plan-stands words=$boot_line\" ;;"),
        format!("  unknown) red \"{READING_MARKER} boot-setup-line=RED-an-unknown-where-the-plan-stands words=$boot_line\" ;;"),
        format!("  *) red '{READING_MARKER} boot-setup-line=RED-the-check-printed-no-line' ;;"),
        String::from("esac"),
    ];
}

fn boot_protection_claims() -> Vec<String> {
    return vec![
        String::from("protection_line=$(grep --max-count=1 '^zfs: boot-protection: ' \"$report\" || true)"),
        String::from("if test -z \"$protection_line\"; then"),
        format!("  red '{READING_MARKER} boot-protection-line=RED-the-check-printed-no-line'"),
        String::from("fi"),
        String::from("case \"$protection_line\" in"),
        format!("  *'was not read'*) red \"{READING_MARKER} boot-protection-line=RED-still-the-unread-unknown words=$protection_line\" ;;"),
        format!("  *'zfs: boot-protection: finding: mount: '*) echo '{READING_MARKER} boot-protection-line=finding-mount' ;;"),
        format!("  *) red \"{READING_MARKER} boot-protection-line=RED-an-answer-a-mounted-checkout-does-not-make words=$protection_line\" ;;"),
        String::from("esac"),
        String::from("printf '%s\\n' \"$protection_line\""),
        format!("echo '{READING_MARKER} boot-protection-checkout={MIGRATION_CHECKOUT}'"),
    ];
}

fn checkout_dataset_claims() -> Vec<String> {
    return vec![
        String::from("dataset_line=$(grep --max-count=1 '^zfs: checkout-dataset: ' \"$report\" || true)"),
        String::from("case \"$dataset_line\" in"),
        format!("  *'{MIGRATION_CHECKOUT_DATASET}'*) echo '{READING_MARKER} checkout-dataset={MIGRATION_CHECKOUT_DATASET}' ;;"),
        format!("  *) red '{READING_MARKER} checkout-dataset=RED-no-line-names-{MIGRATION_CHECKOUT_DATASET}' ;;"),
        String::from("esac"),
    ];
}

fn exit_status_claims() -> Vec<String> {
    return vec![
        String::from("if test \"$doctor_status\" != 0; then"),
        format!("  red \"{READING_MARKER} exit-status=RED-doctor-exited-$doctor_status\""),
        String::from("fi"),
        format!("echo \"{READING_MARKER} exit-status=$doctor_status\""),
    ];
}

/// The marker lines one green reading prints.
pub fn reading_markers() -> Vec<String> {
    return vec![
        format!("{READING_MARKER} section=stands-under-the-marker"),
        format!("{READING_MARKER} one-line-per-check={}", THE_CHECKS.len()),
        format!("{READING_MARKER} boot-setup-line=names-provider-bounds-files-and-datasets"),
        format!("{READING_MARKER} boot-protection-line=finding-mount"),
        format!("{READING_MARKER} boot-protection-checkout={MIGRATION_CHECKOUT}"),
        format!("{READING_MARKER} checkout-dataset={MIGRATION_CHECKOUT_DATASET}"),
        format!("{READING_MARKER} exit-status=0"),
    ];
}

/// The commands one reading runs with an optional planted fault.
pub fn reading_commands(fault: Option<&PlantedFault>) -> Vec<String> {
    let put_back: Vec<String> = match fault {
        Some(found) => found.put_back.clone(),
        None => vec![String::from(":")],
    };
    let mut lines: Vec<String> = vec![
        format!("install --directory --mode=0755 {THE_WRAPPER_FOLDER}"),
        format!("ln --symbolic --force {INSTALLED_PROGRAM} {THE_WRAPPER_PATH}"),
        format!("cd {MIGRATION_CHECKOUT}"),
    ];
    if let Some(found) = fault {
        lines.push(format!("echo '{READING_MARKER} fault={}'", found.name));
        lines.extend(found.plant.iter().cloned());
    }
    lines.extend([
        format!("cd {MIGRATION_CHECKOUT}"),
        format!("if PATH={THE_WRAPPER_FOLDER}:$PATH git monochromatic-git-policy-cli doctor > /root/step19-doctor-standard-output.txt 2> /root/step19-doctor-standard-error.txt; then doctor_status=0; else doctor_status=$?; fi"),
        String::from("cat /root/step19-doctor-standard-output.txt"),
        String::from("cat /root/step19-doctor-standard-error.txt"),
        String::from("the_fault_put_back() {"),
    ]);
    lines.extend(put_back);
    lines.extend([
        String::from("}"),
        String::from("red() {"),
        String::from("  printf '%s\\n' \"$1\""),
        String::from("  the_fault_put_back"),
        String::from("  exit 1"),
        String::from("}"),
        String::from("report=/root/step19-doctor-standard-error.txt"),
    ]);
    lines.extend(section_claims());
    lines.extend(check_line_claims());
    lines.extend(boot_setup_claims());
    lines.extend(boot_protection_claims());
    lines.extend(checkout_dataset_claims());
    lines.extend(exit_status_claims());
    lines.push(String::from("the_fault_put_back"));
    return lines;
}
