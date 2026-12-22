//! What:
//!  The unmounted covered-entry reading between migration and rollback.
//! Why:
//!  The checkout is unmounted,
//!  the flag is read on the underlay,
//!  and the machine is put back before rollback.

use crate::check_guest_checkout_boot_constants::{
    INSTALLED_PROGRAM,
    MIGRATION_CHECKOUT,
    MIGRATION_CHECKOUT_DATASET,
    MIGRATION_HOME_PATH,
};
use crate::check_guest_checkout_boot_migration_doctor::{
    THE_WRAPPER_FOLDER,
    THE_WRAPPER_PATH,
};
use crate::check_guest_checkout_boot_migration_step::MigrationStep;
use crate::check_guest_checkout_boot_migration_switch::require_the_empty_directory;
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

const READING_MARKER: &str = "STEP19-MIGRATION";
const THE_READING: &str = "/root/step19-unmounted-doctor.txt";
const THE_FLAG_IS_CLEARED: &str = "the-flag-is-cleared";

fn pass_claims() -> Vec<String> {
    return vec![
        String::from("case \"$entry_line\" in"),
        String::from("  'zfs: boot-protection: pass: '*) : ;;"),
        format!(
            "  *) red \"{READING_MARKER} unmounted-entry=RED-the-line-is-no-pass words=$entry_line\" ;;"
        ),
        String::from("esac"),
        String::from("case \"$entry_line\" in"),
        String::from("  *'immutable true'*) : ;;"),
        format!(
            "  *) red \"{READING_MARKER} unmounted-entry=RED-the-pass-does-not-name-the-flag words=$entry_line\" ;;"
        ),
        String::from("esac"),
        String::from("case \"$entry_line\" in"),
        String::from("  *'same-device-as-parent true'*) : ;;"),
        format!(
            "  *) red \"{READING_MARKER} unmounted-entry=RED-the-entry-is-no-underlay-entry words=$entry_line\" ;;"
        ),
        String::from("esac"),
        format!(
            "echo '{READING_MARKER} unmounted-entry=pass-immutable-true checkout={MIGRATION_CHECKOUT}'"
        ),
    ];
}

fn flag_claims() -> Vec<String> {
    return vec![
        String::from("case \"$entry_line\" in"),
        format!(
            "  'zfs: boot-protection: finding: immutable: '*) echo '{READING_MARKER} unmounted-entry=finding-immutable' ;;"
        ),
        format!(
            "  *) red \"{READING_MARKER} unmounted-entry=RED-the-cleared-flag-is-no-finding words=$entry_line\" ;;"
        ),
        String::from("esac"),
    ];
}

/// The covered-entry reading step for one fault word,
/// empty when none is named.
pub fn unmounted_entry_step(fault_word: &str) -> Result<MigrationStep, GuestScriptRefusal> {
    if !fault_word.is_empty() && fault_word != THE_FLAG_IS_CLEARED {
        return Err(GuestScriptRefusal::plain(format!(
            "'{fault_word}' names no fault the unmounted reading can plant; it plants {THE_FLAG_IS_CLEARED}"
        )));
    }
    let cleared: bool = fault_word == THE_FLAG_IS_CLEARED;
    let planted: Vec<String> = if cleared {
        vec![
            format!("echo '{READING_MARKER} unmounted-fault={THE_FLAG_IS_CLEARED}'"),
            format!("chattr -i {MIGRATION_CHECKOUT}"),
            format!("lsattr -d {MIGRATION_CHECKOUT}"),
        ]
    } else {
        vec![String::from(":")]
    };
    let flag_back: Vec<String> = if cleared {
        vec![
            format!("chattr +i {MIGRATION_CHECKOUT}"),
            format!("lsattr -d {MIGRATION_CHECKOUT}"),
        ]
    } else {
        vec![String::from(":")]
    };
    let mut commands: Vec<String> = vec![
        format!("install --directory --mode=0755 {THE_WRAPPER_FOLDER}"),
        format!("ln --symbolic --force {INSTALLED_PROGRAM} {THE_WRAPPER_PATH}"),
        format!("zfs unmount {MIGRATION_CHECKOUT}"),
        format!("findmnt --target {MIGRATION_CHECKOUT}"),
    ];
    commands.extend(require_the_empty_directory());
    commands.extend([
        format!("echo \"{READING_MARKER} empty-while-unmounted={MIGRATION_CHECKOUT}\""),
        format!("lsattr -d {MIGRATION_CHECKOUT}"),
    ]);
    commands.extend(planted);
    commands.extend([
        format!("mkdir {MIGRATION_HOME_PATH}/check-boot-protection"),
        format!("cd {MIGRATION_HOME_PATH}/check-boot-protection"),
        String::from("git init --quiet --initial-branch=main"),
        format!("if PATH={THE_WRAPPER_FOLDER}:$PATH git monochromatic-git-policy-cli doctor > /dev/null 2> {THE_READING}; then unmounted_status=0; else unmounted_status=$?; fi"),
        format!("cat {THE_READING}"),
        String::from("the_unmounted_reading_put_back() {"),
    ]);
    commands.extend(flag_back);
    commands.extend([
        String::from("  cd /root"),
        format!("  zfs mount {MIGRATION_CHECKOUT_DATASET}"),
        format!("  mount --make-rprivate {MIGRATION_CHECKOUT}"),
        String::from("}"),
        String::from("red() {"),
        String::from("  printf '%s\\n' \"$1\""),
        String::from("  the_unmounted_reading_put_back"),
        String::from("  exit 1"),
        String::from("}"),
        format!("if test \"$unmounted_status\" != 0; then red \"{READING_MARKER} unmounted-status=RED-doctor-exited-$unmounted_status\"; fi"),
        format!("entry_line=$(grep --max-count=1 '^zfs: boot-protection: ' {THE_READING} || true)"),
        String::from("if test -z \"$entry_line\"; then"),
        format!("  red '{READING_MARKER} unmounted-entry=RED-the-check-printed-no-line'"),
        String::from("fi"),
        String::from("printf '%s\\n' \"$entry_line\""),
    ]);
    if cleared {
        commands.extend(flag_claims());
    } else {
        commands.extend(pass_claims());
    }
    commands.extend([
        String::from("the_unmounted_reading_put_back"),
        format!("echo '{READING_MARKER} unmounted-entry=left-as-found'"),
    ]);
    let markers: Vec<String> = if cleared {
        vec![
            format!("{READING_MARKER} unmounted-entry=finding-immutable"),
            format!("{READING_MARKER} empty-while-unmounted={MIGRATION_CHECKOUT}"),
            format!("{READING_MARKER} unmounted-entry=left-as-found"),
        ]
    } else {
        vec![
            format!("{READING_MARKER} unmounted-entry=pass-immutable-true checkout={MIGRATION_CHECKOUT}"),
            format!("{READING_MARKER} empty-while-unmounted={MIGRATION_CHECKOUT}"),
            format!("{READING_MARKER} unmounted-entry=left-as-found"),
        ]
    };
    return Ok(MigrationStep {
        name: String::from("verify-the-covered-entry-while-unmounted"),
        section: String::from("Protect the covered entry"),
        commands,
        markers: Some(markers),
        log: Some(format!(
            "guest-step19-migration-unmounted-entry-{}.log",
            if cleared { THE_FLAG_IS_CLEARED } else { "no-fault" }
        )),
        timeout_milliseconds: None,
    });
}
