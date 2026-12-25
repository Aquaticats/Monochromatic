//! What:
//!  The doctor report's claim commands and reading markers.
//! Why:
//!  The reading judges the section marker,
//!  check lines,
//!  boot setup,
//!  boot protection,
//!  checkout dataset and exit status in one order.

/// Import the installed program path and the migrated checkout's names.
/// What:
///     `INSTALLED_PROGRAM` is the root-owned handler path the doctor wrapper links to;
///     `MIGRATION_CHECKOUT` is the migrated checkout the commands change into;
///     `MIGRATION_CHECKOUT_DATASET` is the dataset the checkout-dataset check line must name.
/// Why:
///     `reading_commands` links the wrapper to the installed program and runs the doctor from the migrated checkout,
///     and the claim lines compare against those exact names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installedProgram, migrationCheckout, migrationCheckoutDataset } from './fixture.ts';
/// ```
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

/// What:
///     `const THE_SECTIONS_FIRST_WORDS: &str` is the exact phrase the doctor report's first route line carries:
///     `doctor: zfs route: the checks below were answered`.
/// Why:
///     `section_claims` counts its occurrences in the report and refuses unless it stands exactly once,
///     so a report that printed a different heading or printed it twice is red.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theSectionsFirstWords = 'doctor: zfs route: the checks below were answered';
/// ```
const THE_SECTIONS_FIRST_WORDS: &str = "doctor: zfs route: the checks below were answered";
/// What:
///     `const THE_REFUSALS_WORDS: &str` is the phrase `no check could be answered` that a report prints when the doctor
///     refused to answer any check.
/// Why:
///     `section_claims` counts its occurrences and is red when the report holds it at all,
///     because the reading runs against a migrated checkout where every check has an answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theRefusalsWords = 'no check could be answered';
/// ```
const THE_REFUSALS_WORDS: &str = "no check could be answered";
/// What:
///     `const THE_BOOT_SETUP_PASS_WORDS: [&str; 5]` holds the five words a passing `service-unit` check line must
///     carry:
///     `Wants=`,
///     `TimeoutStartSec=`,
///     `TimeoutStopSec=`,
///     `stand unchanged` and `dataset(s) under the checkout`.
/// Why:
///     `boot_setup_claims` builds a shell case pattern from these words and is red when the pass line names no provider
///     bounds,
///     file or dataset;
///     the length is part of the captured word list,
///     not a typed bound.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theBootSetupPassWords = ['Wants=', 'TimeoutStartSec=', 'TimeoutStopSec=', 'stand unchanged', 'dataset(s) under the checkout'];
/// ```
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

/// What:
///     `fn section_claims() -> Vec<String>` answers the shell lines that count the report's section heading and refusal
///     phrases and print either a red line or the section marker.
/// Why:
///     A green doctor report prints the section heading once and the refusal phrase never,
///     so these are the first two claims the reading makes about it;
///     a failed claim calls `red`,
///     which puts any planted fault back and exits 1.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function sectionClaims(): string[] { /* grep --count both phrases; echo the section marker when they hold */ }
/// ```
fn section_claims() -> Vec<String> {
    return vec![
        format!(
            "if test \"$(grep --count --fixed-strings '{THE_SECTIONS_FIRST_WORDS}' \"$report\" || true)\" != 1; then"
        ),
        format!("  red '{READING_MARKER} section=RED-the-sections-first-line-does-not-stand-once'"),
        String::from("fi"),
        format!(
            "if test \"$(grep --count --fixed-strings '{THE_REFUSALS_WORDS}' \"$report\" || true)\" != 0; then"
        ),
        format!("  red '{READING_MARKER} section=RED-the-report-says-no-check-could-be-answered'"),
        String::from("fi"),
        format!("echo '{READING_MARKER} section=stands-under-the-marker'"),
    ];
}

/// What:
///     `fn check_line_claims() -> Vec<String>` answers the shell lines that count the report's `zfs: ` check lines
///     other than `slot-identity`,
///     check their count equals `THE_CHECKS.len()` and their printed names match `THE_CHECKS` in order,
///     and print every finding or unknown check as a not-a-pass line.
/// Why:
///     The doctor prints one line per check in a fixed order,
///     so a missing,
///     duplicated,
///     renamed or reordered check line is proved red here rather than only when a person reads the report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkLineClaims(): string[] { /* compare the ids of the zfs: lines with THE_CHECKS */ }
/// ```
fn check_line_claims() -> Vec<String> {
    let count: String = THE_CHECKS.len().to_string();
    let names_in_order: String = THE_CHECKS.join(" ");
    return vec![
        String::from(
            "check_lines=$(grep '^zfs: ' \"$report\" | grep --count --invert-match '^zfs: slot-identity: ' || true)",
        ),
        String::from(
            "names=$(sed --quiet --regexp-extended 's/^zfs: ([a-z0-9-]+): (pass|finding|unknown): .*$/\\1/p' \"$report\" | grep --invert-match --line-regexp slot-identity || true)",
        ),
        String::from("shaped=$(printf '%s' \"$names\" | grep --count '' || true)"),
        String::from("printed=$(printf '%s\\n' \"$names\" | paste --serial --delimiters=' ')"),
        format!("if test \"$check_lines\" != \"{count}\"; then"),
        format!(
            "  red \"{READING_MARKER} one-line-per-check=RED check-lines=$check_lines expected={count}\""
        ),
        String::from("fi"),
        String::from("if test \"$shaped\" != \"$check_lines\"; then"),
        format!(
            "  red \"{READING_MARKER} one-line-per-check=RED check-lines=$check_lines shaped-lines=$shaped\""
        ),
        String::from("fi"),
        format!("if test \"$printed\" != \"{names_in_order}\"; then"),
        format!("  red \"{READING_MARKER} one-line-per-check=RED order-or-name printed=$printed\""),
        String::from("fi"),
        format!("echo \"{READING_MARKER} one-line-per-check=$check_lines\""),
        format!(
            "sed --quiet --regexp-extended 's/^zfs: ([a-z0-9-]+): (finding|unknown): (.*)$/{READING_MARKER} not-a-pass check=\\1 state=\\2 words=\\3/p' \"$report\""
        ),
    ];
}

/// What:
///     `fn boot_setup_claims() -> Vec<String>` answers the shell lines that read the report's `service-unit` line and,
///     according to its state,
///     require a pass line to name the five `THE_BOOT_SETUP_PASS_WORDS` or print the boot-setup marker.
/// Why:
///     The migrated checkout's boot plan stands,
///     so a `finding`,
///     an `unknown` or a missing line is red,
///     and a pass that names none of the provider bounds,
///     file or dataset is red too.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bootSetupClaims(): string[] { /* inspect the zfs: service-unit: line and echo the boot-setup marker */ }
/// ```
fn boot_setup_claims() -> Vec<String> {
    let pattern: String = format!("*'{}'*", THE_BOOT_SETUP_PASS_WORDS.join("'*'"));
    return vec![
        String::from("boot_line=$(grep --max-count=1 '^zfs: service-unit: ' \"$report\" || true)"),
        String::from(
            "boot_state=$(printf '%s\\n' \"$boot_line\" | sed --quiet --regexp-extended 's/^zfs: service-unit: (pass|finding|unknown): .*$/\\1/p')",
        ),
        String::from("case \"$boot_state\" in"),
        String::from("  pass)"),
        String::from("    case \"$boot_line\" in"),
        format!(
            "      {pattern}) echo '{READING_MARKER} boot-setup-line=names-provider-bounds-files-and-datasets' ;;"
        ),
        format!(
            "      *) red '{READING_MARKER} boot-setup-line=RED-its-pass-names-no-provider-bounds-file-or-dataset' ;;"
        ),
        String::from("    esac ;;"),
        format!(
            "  finding) red \"{READING_MARKER} boot-setup-line=RED-a-finding-where-the-plan-stands words=$boot_line\" ;;"
        ),
        format!(
            "  unknown) red \"{READING_MARKER} boot-setup-line=RED-an-unknown-where-the-plan-stands words=$boot_line\" ;;"
        ),
        format!("  *) red '{READING_MARKER} boot-setup-line=RED-the-check-printed-no-line' ;;"),
        String::from("esac"),
    ];
}

/// What:
///     `fn boot_protection_claims() -> Vec<String>` answers the shell lines that read the report's `boot-protection` line
///     and require the `finding: mount: ` answer,
///     which is what a mounted checkout that is not immutable produces.
/// Why:
///     A missing line or the unread `unknown` wording loses the answer the check exists for,
///     so the reading is red for those;
///     the last line echoes the checkout the protection was checked on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function bootProtectionClaims(): string[] { /* require the boot-protection line to be the finding-mount answer */ }
/// ```
fn boot_protection_claims() -> Vec<String> {
    return vec![
        String::from(
            "protection_line=$(grep --max-count=1 '^zfs: boot-protection: ' \"$report\" || true)",
        ),
        String::from("if test -z \"$protection_line\"; then"),
        format!("  red '{READING_MARKER} boot-protection-line=RED-the-check-printed-no-line'"),
        String::from("fi"),
        String::from("case \"$protection_line\" in"),
        format!(
            "  *'was not read'*) red \"{READING_MARKER} boot-protection-line=RED-still-the-unread-unknown words=$protection_line\" ;;"
        ),
        format!(
            "  *'zfs: boot-protection: finding: mount: '*) echo '{READING_MARKER} boot-protection-line=finding-mount' ;;"
        ),
        format!(
            "  *) red \"{READING_MARKER} boot-protection-line=RED-an-answer-a-mounted-checkout-does-not-make words=$protection_line\" ;;"
        ),
        String::from("esac"),
        String::from("printf '%s\\n' \"$protection_line\""),
        format!("echo '{READING_MARKER} boot-protection-checkout={MIGRATION_CHECKOUT}'"),
    ];
}

/// What:
///     `fn checkout_dataset_claims() -> Vec<String>` answers the shell lines that require the report's
///     `checkout-dataset` line to name `MIGRATION_CHECKOUT_DATASET`.
/// Why:
///     The migrated checkout must be judged on the dataset the migration made for it,
///     so a report that names any other dataset prints a red line instead of the dataset marker.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function checkoutDatasetClaims(): string[] { /* require the checkout-dataset line to name the migrated dataset */ }
/// ```
fn checkout_dataset_claims() -> Vec<String> {
    return vec![
        String::from(
            "dataset_line=$(grep --max-count=1 '^zfs: checkout-dataset: ' \"$report\" || true)",
        ),
        String::from("case \"$dataset_line\" in"),
        format!(
            "  *'{MIGRATION_CHECKOUT_DATASET}'*) echo '{READING_MARKER} checkout-dataset={MIGRATION_CHECKOUT_DATASET}' ;;"
        ),
        format!(
            "  *) red '{READING_MARKER} checkout-dataset=RED-no-line-names-{MIGRATION_CHECKOUT_DATASET}' ;;"
        ),
        String::from("esac"),
    ];
}

/// What:
///     `fn exit_status_claims() -> Vec<String>` answers the shell lines that print a red line when `doctor_status` is not
///     zero and otherwise echo the exit-status marker.
/// Why:
///     The doctor command's own exit status is part of a green reading,
///     so a report with every marker still fails the reading when the command ended nonzero.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function exitStatusClaims(): string[] { /* red unless doctor_status === '0'; echo the exit-status marker */ }
/// ```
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
        format!("if PATH={THE_WRAPPER_FOLDER}:$PATH git monochromatic-git-policy-cli doctor --every-line > /root/step19-doctor-standard-output.txt 2> /root/step19-doctor-standard-error.txt; then doctor_status=0; else doctor_status=$?; fi"),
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
