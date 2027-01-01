//! What:
//!  The unmounted covered-entry reading between migration and rollback.
//! Why:
//!  The checkout is unmounted,
//!  the flag is read on the underlay,
//!  and the machine is put back before rollback.

/// Import the migration fixture names the unmounted reading's commands spell.
/// What:
///     `INSTALLED_PROGRAM` is the root-owned handler the doctor wrapper links to;
///     `MIGRATION_CHECKOUT` is the checkout that is unmounted and later remounted;
///     `MIGRATION_CHECKOUT_DATASET` is the dataset remounted at that path;
///     `MIGRATION_HOME_PATH` is the home dataset path where the empty check folder is made.
/// Why:
///     The reading unmounts the migrated checkout,
///     runs the doctor from a new repository under the home path and remounts the checkout dataset afterwards.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { installedProgram, migrationCheckout, migrationCheckoutDataset, migrationHomePath } from './fixture.ts';
/// ```
use crate::check_guest_checkout_boot_constants::{
    INSTALLED_PROGRAM,
    MIGRATION_CHECKOUT,
    MIGRATION_CHECKOUT_DATASET,
    MIGRATION_HOME_PATH,
};
/// Import the wrapper folder and path the doctor is started through.
/// What:
///     `THE_WRAPPER_FOLDER` is `/usr/local/libexec/the-migrations-report`,
///     which is put first on `PATH`;
///     `THE_WRAPPER_PATH` is the `git` link inside it that points at `INSTALLED_PROGRAM`.
/// Why:
///     The reading starts the doctor through that `git` link,
///     and it creates and links the same wrapper the doctor report reading uses.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { theWrapperFolder, theWrapperPath } from './migration-doctor-report.ts';
/// ```
use crate::check_guest_checkout_boot_migration_doctor::{
    THE_WRAPPER_FOLDER,
    THE_WRAPPER_PATH,
};
/// Import the record of one named migration step.
/// What:
///     `MigrationStep` holds a step's name,
///     section heading,
///     command lines,
///     optional markers,
///     optional log name and optional timeout.
/// Why:
///     `unmounted_entry_step` returns the unmounted reading as one such step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// interface MigrationStep { name: string; section: string; commands: string[]; markers?: string[]; log?: string; timeoutMilliseconds?: number }
/// ```
use crate::check_guest_checkout_boot_migration_step::MigrationStep;
/// Import the empty-directory proof the reading runs while the checkout is unmounted.
/// What:
///     `require_the_empty_directory` answers the shell lines that require the unmounted checkout and the original folder
///     to be empty directories with the recorded stat and inode values.
/// Why:
///     An unmounted checkout path must show the empty folder under it,
///     so the reading proves that before it asks the doctor about the underlay entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { requireTheEmptyDirectory } from './migration-checkout-switch.ts';
/// ```
use crate::check_guest_checkout_boot_migration_switch::require_the_empty_directory;
/// Import the typed refusal the guest helpers return.
/// What:
///     `GuestScriptRefusal` keeps the original error class,
///     `GuestDriverError` or a plain `Error`,
///     beside the exact sentence a person reads.
/// Why:
///     `unmounted_entry_step` answers `Result<MigrationStep, GuestScriptRefusal>`,
///     so a fault word the reading cannot plant refuses in the plain-error class the captured TypeScript threw.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// throw new Error("'no-such-fault' names no fault the unmounted reading can plant; it plants the-flag-is-cleared");
/// ```
use git_policy_cli_container_tests::guest_script_refusal::GuestScriptRefusal;

/// What:
///     `const READING_MARKER: &str` is `STEP19-MIGRATION`,
///     the word every red and green line of the migration readings starts with.
/// Why:
///     The unmounted reading prints its markers and red lines under this word,
///     so a log reader can find them among the doctor's own lines.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const readingMarker = 'STEP19-MIGRATION';
/// ```
const READING_MARKER: &str = "STEP19-MIGRATION";
/// What:
///     `const THE_READING: &str` is `/root/step19-unmounted-doctor.txt`,
///     the guest file the doctor's standard error is written to and the reading greps.
/// Why:
///     The commands redirect the doctor's report there and read its boot-protection line from that one file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theReading = '/root/step19-unmounted-doctor.txt';
/// ```
const THE_READING: &str = "/root/step19-unmounted-doctor.txt";
/// What:
///     `const THE_FLAG_IS_CLEARED: &str` is `the-flag-is-cleared`,
///     the word that asks the reading to remove the immutable flag before the doctor runs.
/// Why:
///     The driver's `STEP19_MIGRATION_UNMOUNTED_FAULT` is compared against it,
///     and it also names the planted fault's log file.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theFlagIsCleared = 'the-flag-is-cleared';
/// ```
const THE_FLAG_IS_CLEARED: &str = "the-flag-is-cleared";

/// What:
///     `fn pass_claims() -> Vec<String>` answers the shell lines that require the boot-protection line to be a `pass:`
///     that names `immutable true` and `same-device-as-parent true`,
///     and print the unmounted-entry marker.
/// Why:
///     With the flag still on the underlay entry the entry is protected and is an underlay entry,
///     so a finding,
///     a pass without those words or a missing line prints a red line through `red`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function passClaims(): string[] { /* case-match the boot-protection pass line for immutable and same-device-as-parent */ }
/// ```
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

/// What:
///     `fn flag_claims() -> Vec<String>` answers the shell lines that require the boot-protection line to be the
///     `finding: immutable: ` answer and print the finding-immutable marker.
/// Why:
///     With the flag cleared the entry is no longer immutable,
///     so the doctor's finding is the expected answer and a pass or a missing line is red.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function flagClaims(): string[] { /* require the finding-immutable line; echo the finding-immutable marker */ }
/// ```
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
        format!("if PATH={THE_WRAPPER_FOLDER}:$PATH git monochromatic-git-policy-cli doctor --every-line > /dev/null 2> {THE_READING}; then unmounted_status=0; else unmounted_status=$?; fi"),
        format!("cat {THE_READING}"),
        String::from("the_unmounted_reading_put_back() {"),
    ]);
    commands.extend(flag_back);
    commands.extend([
        String::from("  cd /root"),
        format!("  zfs mount {MIGRATION_CHECKOUT_DATASET}"),
        format!("  mount --make-rshared {MIGRATION_CHECKOUT}"),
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
            format!(
                "{READING_MARKER} unmounted-entry=pass-immutable-true checkout={MIGRATION_CHECKOUT}"
            ),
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
            if cleared {
                THE_FLAG_IS_CLEARED
            } else {
                "no-fault"
            }
        )),
        timeout_milliseconds: None,
    });
}
