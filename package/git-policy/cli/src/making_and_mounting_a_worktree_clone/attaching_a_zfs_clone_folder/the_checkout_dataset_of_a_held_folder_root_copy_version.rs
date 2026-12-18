//! What:
//!  The version of the root-owned copy of this program installed on the machine,
//!  the release that first required a shared checkout,
//!  and the sentences that name an old copy as the cause and the changeover as the cure.
//! Why:
//!  A release whose removal unmounts at the slot needs the checkout's mount shared,
//!  and an older root copy keeps making that mount private on every root run and boot.
//!  A decline that only asks for the mount made shared would be undone by the next root run,
//!  so the program and `doctor` name the old copy and the commands that replace it first.
//!  The version line is read through the file's own `--version` answer,
//!  bounded like every other program this crate starts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const older: boolean = rootCopyIsOlderThanTheSharedCheckout(versionLine);
//! const sentence: string = oldRootCopyDecline({ mount, canonical, versionLine });
//! ```

use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::mounted_disks_and_their_options::MountFacts;
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::PLUMBING_STEP_CEILING;
use monochromatic_starting_and_watching_programs::starting_programs_catching_signals_and_keeping_their_output::captured_child_run_to_its_end::output_of_within_bound;
use std::path::Path;
use std::process::Command;

/// The path root's copy of this program is installed at.
/// Why:
///  The root modes' install path and this message name one file,
///  so a moved install path is one change.
pub(crate) const ROOT_COPY_PATH: &str =
    "/usr/libexec/monochromatic-git-policy-cli/history_event-mount_git_worktree_clone_datasets";

/// The first release whose removal unmounts at the slot and therefore needs a shared checkout.
/// Why:
///  A root copy older than this one makes the checkout private on every root run and boot,
///  so a private checkout is its doing until root's copy is replaced.
pub(crate) const FIRST_RELEASE_WITH_A_SHARED_CHECKOUT: &str = "0.6.1-alpha.110";

/// The argument that makes a root copy print its version line and act on nothing else.
const VERSION_ARGUMENT: &str = "--version";

/// What:
///  One release number the version line names.
/// Why:
///  Older and newer `alpha` releases compare numerically,
///  and a final release is newer than every alpha of the same core version.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Release = { major: number; minor: number; patch: number; alpha?: number };
/// ```
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Release {
    /// The first dotted number.
    major: u64,
    /// The second dotted number.
    minor: u64,
    /// The third dotted number.
    patch: u64,
    /// The alpha number,
    /// or nothing for a final release.
    alpha: Option<u64>,
}

impl Release {
    /// What:
    ///  Whether this release came before another.
    /// Why:
    ///  The changeover threshold is fixed in code,
    ///  so a root copy's own version decides whether the old-root explanation applies.
    fn is_earlier_than(
        self,
        other: Self,
    ) -> bool {
        let core: (u64, u64, u64) = (self.major, self.minor, self.patch);
        let other_core: (u64, u64, u64) = (other.major, other.minor, other.patch);
        if core != other_core {
            return core < other_core;
        }
        return match (self.alpha, other.alpha) {
            (None, None) => false,
            (None, Some(_)) => false,
            (Some(_), None) => true,
            (Some(left), Some(right)) => left < right,
        };
    }
}

/// Read one release word:
/// three dotted numbers and an optional `alpha` number.
fn release_of_word(word: &str) -> Option<Release> {
    let (core, before): (&str, Option<&str>) = match word.split_once('-') {
        Some((core, before)) => (core, Some(before)),
        None => (word, None),
    };
    let mut parts = core.split('.');
    let major: u64 = parts.next()?.parse().ok()?;
    let minor: u64 = parts.next()?.parse().ok()?;
    let patch: u64 = parts.next()?.parse().ok()?;
    if parts.next().is_some() {
        return None;
    }
    let alpha: Option<u64> = match before {
        None => None,
        Some(text) => Some(text.strip_prefix("alpha.")?.parse().ok()?),
    };
    return Some(Release {
        major,
        minor,
        patch,
        alpha,
    });
}

/// Read the release word at the end of a version line.
fn release_of_version_line(line: &str) -> Option<Release> {
    return release_of_word(line.split_whitespace().last()?);
}

/// What:
///  Whether a root copy printing this line is older than the release that first required a shared checkout.
/// Why:
///  Only a newer-or-equal root copy is proved to keep the checkout shared;
///  an unreadable or unrecognized line is treated as no proved cause,
///  and the plain make-shared advice remains.
pub(crate) fn root_copy_is_older_than_the_shared_checkout(line: &str) -> bool {
    let Some(found) = release_of_version_line(line) else {
        return false;
    };
    let Some(threshold) = release_of_word(FIRST_RELEASE_WITH_A_SHARED_CHECKOUT) else {
        return false;
    };
    return found.is_earlier_than(threshold);
}

/// What:
///  The version line an installed copy of this program prints,
///  or nothing when it cannot be read.
/// Why:
///  A missing or silent install is already reported by the installation check,
///  and this reading only supplies the old-root explanation when a version was proved.
pub(crate) fn version_line_of(path: &Path) -> Option<String> {
    let mut command: Command = Command::new(path);
    command.arg(VERSION_ARGUMENT);
    let output = output_of_within_bound(&mut command, PLUMBING_STEP_CEILING).ok()?;
    if !output.status.success() {
        return None;
    }
    let text: String = String::from_utf8_lossy(output.stdout.as_slice()).into_owned();
    for line in text.lines() {
        let trimmed: &str = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        return Some(String::from(trimmed));
    }
    return None;
}

/// What:
///  The version line of an installed copy only when it is older than the shared-checkout release.
/// Why:
///  The caller names the old root copy as the cause only after proving the copy it read is old.
pub(crate) fn old_root_copy_line(path: &Path) -> Option<String> {
    let line: String = version_line_of(path)?;
    if root_copy_is_older_than_the_shared_checkout(line.as_str()) {
        return Some(line);
    }
    return None;
}

/// What:
///  The ordered commands that replace root's old copy and make the checkout shared.
/// Why:
///  Replacing root's copy first is what stops every later root run undoing the mount change;
///  rewriting the units,
///  reloading the manager and making the checkout shared complete the change.
pub(crate) fn changeover_commands_sentence(
    checkout: &Path,
    executable: Option<&Path>,
) -> String {
    let checkout_operand: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_under_a_dot_slash(checkout.as_os_str().as_encoded_bytes());
    let source_operand: String = match executable {
        Some(path) => monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_under_a_dot_slash(path.as_os_str().as_encoded_bytes()),
        None => monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_under_a_dot_slash(b"/path/to/this/release-executable"),
    };
    let destination_operand: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_under_a_dot_slash(ROOT_COPY_PATH.as_bytes());
    let handler_operand: String = monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::operand_under_a_dot_slash(ROOT_COPY_PATH.as_bytes());
    return format!(
        "first `sudo --non-interactive install --mode=0755 --owner=root --group=root -- {source_operand} {destination_operand}`, then `sudo --non-interactive {handler_operand} monochromatic-git-policy-cli zfs-root write-boot-units --checkout {checkout_operand} --replace` and reload the manager, then `sudo --non-interactive mount --make-rshared {checkout_operand}`"
    );
}

/// What:
///  The sentence a clone attach gives for a checkout that is not a whole shared ZFS mount,
///  naming an old root copy and the changeover when one was proved.
/// Why:
///  The plain make-shared advice is right when no old root copy stands,
///  and it is undone at the next root run when one does,
///  so one function decides which sentence the refusal carries.
pub(crate) fn shared_checkout_sentence(
    mount: &MountFacts,
    canonical: &Path,
    old_root_version_line: Option<&str>,
) -> String {
    if let Some(version_line) = old_root_version_line {
        return old_root_copy_decline_sentence(mount, canonical, version_line, None);
    }
    return format!(
        "the checkout must be a whole shared ZFS mount. Mount {} has root {} and propagation fields {:?}. Have the administrator verify the mounted dataset and make its root shared at the checkout (`mount --make-shared`) before restarting the service. Keep the recorded folder identities.",
        mount.mount_id,
        mount.root.display(),
        mount.optional_fields
    );
}

/// What:
///  The sentence for a clone attach that met a private checkout while root's copy is old.
/// Why:
///  The old root copy keeps making the checkout private on every root run and boot,
///  so making this mount shared alone would be undone;
///  the message names the old version and the changeover commands instead.
pub(crate) fn old_root_copy_decline_sentence(
    mount: &MountFacts,
    canonical: &Path,
    version_line: &str,
    executable: Option<&Path>,
) -> String {
    let commands: String = changeover_commands_sentence(canonical, executable);
    return format!(
        "the checkout must be a whole shared ZFS mount. Mount {} has root {} and propagation fields {:?}. Root's copy of this program at {ROOT_COPY_PATH} prints `{version_line}`, older than {FIRST_RELEASE_WITH_A_SHARED_CHECKOUT}, and makes the checkout private on every root run, so making this mount shared alone would be undone. Replace root's copy first: {commands}. Keep the recorded folder identities.",
        mount.mount_id,
        mount.root.display(),
        mount.optional_fields
    );
}

/// What:
///  The `doctor` finding for a private checkout while root's copy is old.
/// Why:
///  `doctor` otherwise prints the make-shared command,
///  which the next root run would undo;
///  the old-root finding names the version and the changeover commands instead.
pub(crate) fn old_root_copy_doctor_sentence(
    checkout: &Path,
    state: &str,
    version_line: &str,
    executable: Option<&Path>,
) -> String {
    let commands: String = changeover_commands_sentence(checkout, executable);
    return format!(
        "the checkout's mount is not shared ({state}), and the route needs its unmount to reach the copies other namespaces hold. Root's copy of this program at {ROOT_COPY_PATH} prints `{version_line}`, older than {FIRST_RELEASE_WITH_A_SHARED_CHECKOUT}, and makes the checkout private on every root run, so making the mount shared now would be undone. Replace root's copy first: {commands}"
    );
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_checkout_dataset_of_a_held_folder_root_copy_version_tests.rs"]
mod tests;
