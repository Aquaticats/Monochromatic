//! What:
//!  The lines the filesystem section prints,
//!  case by case:
//!  btrfs as a subvolume and btrfs as an ordinary directory,
//!  overlayfs,
//!  ZFS,
//!  and any other filesystem,
//!  each with the exact commands that change what can be changed.
//! Why:
//!  Pure wording over the facts beside this file,
//!  so every case is tested on built facts
//!  and the exact-output controls of the doctor and the management command stay independent of the host they run on.
//!  A command is printed and never run.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const text = renderSection(facts);
//! ```

/// The facts the wording is written from.
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_filesystem_the_host_facts::{
    FilesystemFacts,
    MountSummary,
    kernel_value,
};
/// The conversion command a person runs,
/// which the layout of the checkout decides.
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::checkout_layout::conversion_command;
/// What one disk is.
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::FilesystemKind;
/// The quoting of one word for a shell command a person pastes.
use monochromatic_fix_packages_after_copying_a_folder::repairing_installed_packages::quoting_bytes_for_a_shell_command::shell_quote;
/// The bytes of a path,
/// which a shell command of this machine may hold as they are.
use std::os::unix::ffi::OsStrExt;
/// `Path` is a borrowed filesystem path of raw bytes.
use std::path::Path;

/// The first words of the first line of the section,
/// which a caller can cut the section off at.
pub const SECTION_MARKER: &str = "git monochromatic-git-policy-cli doctor: filesystem:";

/// The mount option that lets a regular user delete a subvolume in one step.
pub const REMOVAL_OPTION: &str = "user_subvol_rm_allowed";

/// The wording for a filesystem that is neither btrfs nor overlayfs.
fn other_lines(facts: &FilesystemFacts) -> Vec<String> {
    return vec![format!(
        "{} {} is on a filesystem other than btrfs, overlayfs or ZFS. `git worktree add` uses Git's own checkout there, and no faster method applies (XFS made with reflink support clones the tracked files of a clean worktree instead).",
        SECTION_MARKER,
        facts.root.display()
    )];
}

/// The wording for overlayfs.
fn overlay_lines(facts: &FilesystemFacts) -> Vec<String> {
    return vec![
        format!(
            "{} {} is on overlayfs.",
            SECTION_MARKER,
            facts.root.display()
        ),
        String::from(
            "  Cloning a file's data into another file inside the same overlay works, so the wrapper's copy of ignored files uses clones there, and `git worktree add` clones the tracked files of a clean worktree instead of letting Git check them out; a snapshot does not apply, because snapshots need a btrfs subvolume and the btrfs under an overlay cannot be addressed from inside it.",
        ),
        String::from(
            "  Git's own checkout, which the wrapper falls back to when the worktree it is run from is not clean, was several times slower on an overlay than on btrfs in one measurement (doc/planning/cli-git-btrfs-worktree.md, section Overlayfs).",
        ),
    ];
}

/// What:
///  The wording for ZFS.
/// Why:
///   One dataset shares blocks and another does not,
/// so "no faster method applies" is false here and the
///  person is told which slots get the reflink;
/// the full ZFS report,
/// with the clone route's mounts and removal,
///  is the ZFS plan's doctor step.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const zfsLines = (facts) => [`${SECTION_MARKER} ${facts.root} is on a ZFS dataset.`, '  ...'];
/// ```
fn zfs_lines(facts: &FilesystemFacts) -> Vec<String> {
    return vec![
        format!(
            "{} {} is on a ZFS dataset.",
            SECTION_MARKER,
            facts.root.display()
        ),
        String::from(
            "  Cloning a file's data into another file inside one ZFS dataset works where the pool's block cloning is enabled, which the first clone proves: a refused `FICLONE` ends the clone rung in Git's own checkout and never becomes a copy of the bytes. The wrapper's copy of ignored files uses clones there, and `git worktree add` clones the tracked files of a clean worktree when the worktree it is run from and the slot of the new one are in the same dataset: a slot under `.claude/worktrees` in the checkout's own dataset is.",
        ),
        String::from(
            "  A slot on another dataset gets Git's own checkout instead, and so does a slot a mounted ZFS clone already occupies, because a mounted clone is a dataset of its own; a snapshot does not apply on ZFS at all.",
        ),
    ];
}

/// The value with the option added:
/// inside the closing quote of a quoted value,
/// at the end of any other.
fn with_removal_option(raw: &str) -> String {
    if raw.starts_with('"')
        && raw.len() > 1
        && let Some(inner) = raw.strip_suffix('"')
    {
        return format!("{inner},{REMOVAL_OPTION}\"");
    }
    return format!("{raw},{REMOVAL_OPTION}");
}

/// Whether a comma-separated mount option list names the removal option as one of its words.
fn lists_removal_option(options: &str) -> bool {
    for option in options.split(',') {
        if option == REMOVAL_OPTION {
            return true;
        }
    }
    return false;
}

/// The persistent way to set the option on an ostree host,
/// for the filesystem the kernel command line configures.
fn kernel_argument_lines(facts: &FilesystemFacts) -> Vec<String> {
    return match facts.kernel_rootflags.as_slice() {
        [old] if lists_removal_option(&kernel_value(old)) => vec![format!(
            "  Kept across boots: the running kernel command line already lists `{REMOVAL_OPTION}` in `rootflags=`, so a mount that lacks it was made before that; reboot, and compare with the output of `rpm-ostree kargs`."
        )],
        [old] => vec![
            String::from(
                "  Kept across boots on this ostree host, then reboot (the value is the `rootflags=` of the running kernel command line; compare it with the output of `rpm-ostree kargs` before running):",
            ),
            format!(
                "    sudo rpm-ostree kargs {} {}",
                shell_quote(format!("--delete=rootflags={old}").as_bytes()),
                shell_quote(format!("--append=rootflags={}", with_removal_option(old)).as_bytes())
            ),
            String::from(
                "  Use delete and append, not `--replace`: the value contains `=`, and libostree splits each argument at the first `=`, so `--replace=rootflags=...` reads the old value as only the part before the next `=`.",
            ),
        ],
        [] => vec![String::from(
            "  Kept across boots: this ostree host's kernel command line has no `rootflags=` word, so the mount options come from somewhere else (for example `/etc/fstab`); add the option there.",
        )],
        _ => vec![String::from(
            "  Kept across boots: this host's kernel command line has several `rootflags=` words, so no single command is printed; edit them with `rpm-ostree kargs --editor`.",
        )],
    };
}

/// The commands that make the removal option active,
/// for the host the facts describe.
fn removal_option_lines(
    facts: &FilesystemFacts,
    mount: &MountSummary,
) -> Vec<String> {
    let mount_point: &Path = mount.mount_point.as_path();
    let mut lines: Vec<String> = vec![
        format!(
            "  The mount {} lacks `{REMOVAL_OPTION}`. Without it, `git worktree remove` of a worktree that is a subvolume works but unlinks its files one by one; with it, the wrapper deletes a clean worktree's subvolume with one call.",
            mount_point.display()
        ),
        format!(
            "  Active until the next boot or unmount: sudo mount --options remount,{REMOVAL_OPTION} {}",
            shell_quote(mount_point.as_os_str().as_bytes())
        ),
    ];
    let on_root_filesystem: bool = facts.root_source.as_deref() == Some(mount.source.as_str());
    if facts.ostree_booted && on_root_filesystem {
        lines.extend(kernel_argument_lines(facts));
    } else if facts.ostree_booted {
        lines.push(format!("  Kept across boots: {} is not the root filesystem, so the kernel command line's `rootflags=` does not apply to it; add the option to its `/etc/fstab` entry or its systemd mount unit, then reboot.", mount_point.display()));
    } else {
        lines.push(format!("  Kept across boots on a conventional host: add `{REMOVAL_OPTION}` to the options of this filesystem's entry in /etc/fstab (every btrfs entry that shares its filesystem), then reboot."));
    }
    return lines;
}

/// The wording for btrfs.
fn btrfs_lines(facts: &FilesystemFacts) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    if facts.root_is_subvolume {
        lines.push(format!(
            "{} {} is a btrfs subvolume.",
            SECTION_MARKER,
            facts.root.display()
        ));
        lines.push(String::from("  `git worktree add` makes the new worktree from a snapshot of the worktree it is run from when that worktree is clean, and makes every new worktree a subvolume, so the next one can be a snapshot too. A worktree that is not clean, has a sparse checkout or worktree-specific configuration, or has a nested worktree that is an ordinary directory is cloned file by file instead, or checked out by Git."));
    } else {
        lines.push(format!(
            "{} {} is on btrfs but is an ordinary directory, not a subvolume.",
            SECTION_MARKER,
            facts.root.display()
        ));
        lines.push(String::from("  Making it a subvolume can help with performance: `git worktree add` then makes the new worktree from a btrfs snapshot of the worktree it is run from, which took a median of 0.35 s to 1.09 s in the design measurements, against 2.1 s to 2.7 s for Git's checkout and 28.35 s with an ignored tree of 72 thousand entries, and shares every data block with its source (doc/planning/cli-git-btrfs-worktree.md, section Measurements)."));
        lines.push(String::from("  Until then `git worktree add` clones the tracked files of a clean worktree, which shares disk but takes about as long as Git's checkout, and makes every new worktree a subvolume that later ones can be snapshotted from; worktrees that exist already as ordinary directories stay ordinary. The conversion keeps the original tree until you delete it."));
        lines.push(String::from("  Stop agent sessions and editors that have their working directory inside the checkout first, then:"));
        lines.push(format!(
            "    git monochromatic-git-policy-cli {} --dry-run",
            conversion_command(facts.layout)
        ));
        lines.push(format!(
            "    git monochromatic-git-policy-cli {}",
            conversion_command(facts.layout)
        ));
    }
    match &facts.mount {
        Some(mount) if mount.has_removal_option => {
            lines.push(format!("  The mount {} has `{REMOVAL_OPTION}`: `git worktree remove` deletes a clean subvolume worktree in one call.", mount.mount_point.display()));
        }
        Some(mount) => lines.extend(removal_option_lines(facts, mount)),
        None => lines.push(String::from(
            "  The mount table could not be read, so `user_subvol_rm_allowed` was not checked.",
        )),
    }
    return lines;
}

/// What:
///  The section text for the facts:
/// lines ending in a line feed,
/// the first beginning with `SECTION_MARKER`.
/// Why:
///   Pure wording,
/// so every case is tested without the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const text = renderSection(facts);
/// ```
pub fn render_section(facts: &FilesystemFacts) -> String {
    let lines: Vec<String> = match facts.kind {
        FilesystemKind::Btrfs => btrfs_lines(facts),
        FilesystemKind::Overlayfs => overlay_lines(facts),
        FilesystemKind::Zfs => zfs_lines(facts),
        FilesystemKind::Other => other_lines(facts),
    };
    let mut text: String = lines.join("\n");
    text.push('\n');
    return text;
}
