//! What:
//!  The filesystem section of `git monochromatic-git-policy-cli doctor`:
//!  the facts of the checkout Git named for the command,
//!  read from the running system within one ceiling,
//!  and whether that checkout stands on a ZFS dataset.
//! Why:
//!  Everything here is informational:
//!  the section goes to standard error after the hook report and never changes the exit status,
//!  and a read that takes longer than the ceiling says so in one line
//!  rather than leaving the section out or waiting without end.
//!  The facts are read by the file before this one and written by the one above it,
//!  so this file holds only the two faces the command calls and the two verdicts its route asks for.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const section = checkoutSection(checkoutGitNamed, layout); // '' when no checkout was found
//! ```

/// The job of such a read,
/// run on a thread of its own.
use monochromatic_parallel_work_within_a_budget::running_independent_jobs_side_by_side::work_awaited_within_a_ceiling::work_within;
/// The facts of one checkout,
/// read from the running system.
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_filesystem_the_host_facts::gather_facts;
/// The marker a caller cuts the section off at,
/// and the wording the facts are printed by.
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::doctor_filesystem_the_lines_it_prints::{
    SECTION_MARKER,
    render_section,
};
/// How the checkout the section describes is laid out.
use crate::the_doctor_report_of_your_setup::checking_that_your_setup_works::checkout_layout::CheckoutLayout;
/// The ceiling of a read of the host's facts.
use crate::waits_logs_names_and_checksums_used_everywhere::how_long_the_program_waits_for_git_steps::longest_waits::REPORT_SCAN_CEILING;
/// What one disk is,
/// and the crate's one `statfs` reader.
use crate::linux_file_and_disk_calls::which_disk_a_folder_is_on::which_kind_of_disk_a_folder_is_on::{
    FilesystemKind,
    filesystem_kind,
};
/// `Path`/`PathBuf` are borrowed/owned filesystem paths.
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  The section for the checkout Git named for the command,
/// read from the running system;
/// empty when its file system cannot be
///  identified.
/// Why:
///   This is what the command appends to the doctor's standard error.
/// The checkout is the one Git reported for
///  where the command runs,
/// so a worktree,
/// `-C`,
/// `--git-dir` and a repository whose Git directory lives elsewhere all lead to a
///  directory that is a checkout,
/// and a repository without one (a bare repository) gets no line.
///  A basename is not a layout proof:
/// reading the directory above the common Git directory measured the metadata
///  directory of a separate Git
/// directory and the parent directory of a bare repository,
/// and told the person to migrate
///  those.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const section = checkoutSection(checkoutGitNamed, layout);
/// ```
pub fn checkout_section(
    checkout: &Path,
    layout: CheckoutLayout,
) -> String {
    return checkout_section_with(
        section_of_the_checkout,
        REPORT_SCAN_CEILING,
        checkout,
        layout,
    );
}

/// What:
///  What one read of the host's facts answers,
/// as a function pointer,
/// so a control can stand a read that never answers where the file system stands.
///  `CheckoutLayout` is how the checkout it is asked about is laid out.
/// Why:
///  `statfs`,
/// the subvolume check and the mount table wait in the kernel on a mount whose server stopped
///  answering,
/// so the read is a value the section is given rather than a call it makes itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostFactsRead = (checkout: string, layout: CheckoutLayout) => string;
/// ```
pub type HostFactsRead = fn(&Path, CheckoutLayout) -> String;

/// What:
///  The section's own facts read:
/// the checkout's file system kind,
/// its subvolume state,
/// its mount and the kernel command
///  line,
/// or nothing when its file system cannot be identified.
/// Why:
///   This is the read the ceiling is placed on.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sectionOfTheCheckout = (checkout, layout) => { ... };
/// ```
fn section_of_the_checkout(
    checkout: &Path,
    layout: CheckoutLayout,
) -> String {
    return match gather_facts(checkout, layout) {
        Some(facts) => render_section(&facts),
        None => String::new(),
    };
}

/// What:
///  `checkout_section` with the facts read and the ceiling given.
/// Why:
///   A read that gives no answer within the ceiling becomes one line that says so,
/// because a report that
///  silently left the section out would read as "nothing to say about this file system".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// checkoutSectionWith(sectionOfTheCheckout, REPORT_SCAN_CEILING, checkout, layout);
/// ```
pub fn checkout_section_with(
    reader: HostFactsRead,
    ceiling: std::time::Duration,
    checkout: &Path,
    layout: CheckoutLayout,
) -> String {
    let named: PathBuf = checkout.to_path_buf();
    let read: Option<String> = work_within(ceiling, move || {
        return reader(named.as_path(), layout);
    });
    return match read {
        Some(text) => text,
        None => format!(
            "{SECTION_MARKER} the host facts of {} could not be read within {ceiling:?}, so nothing is said about its file system\n",
            checkout.display()
        ),
    };
}

/// What:
///  Whether the checkout Git named stands on a ZFS dataset,
///  which is where the wrapper's own ZFS clone route can serve an add,
///  or false when Git named no checkout or the read gave no answer.
/// Why:
///  `doctor` prints the account companion's group drop only where that route can
///  apply (the alpha.47 release pass's Low 9):
///  the report says every managed ZFS add goes ahead,
///  which is a sentence about a host whose checkout is a ZFS dataset,
///  so a person on another file system reads nothing about it.
///  A read that gives no answer within the ceiling answers false,
///  for the reason the section itself says nothing when it could not read the host.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const onZfs = (checkout) => checkout !== undefined && theCheckoutIsAZfsDatasetWith(aHostKind, REPORT_SCAN_CEILING, checkout);
/// ```
pub fn the_checkout_is_a_zfs_dataset(checkout: Option<&Path>) -> bool {
    // What: Git named no checkout, so the route has nothing to serve here.
    // Why: a bare repository is no ZFS dataset of this route's, and its section says nothing either.
    let Some(named) = checkout else {
        return false;
    };
    return the_checkout_is_a_zfs_dataset_with(a_host_kind, REPORT_SCAN_CEILING, named);
}

/// What:
///  The read that answers one path's file system kind,
///  or nothing when the answer could not be read,
///  as a value a control stands in for.
/// Why:
///  The verdict is a `statfs` of the checkout,
///  which waits on a mount whose server stopped answering,
///  so a control drives every answer without a file system of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type HostKindRead = (path: string) => FilesystemKind | undefined;
/// ```
pub type HostKindRead = fn(&Path) -> Option<FilesystemKind>;

/// What:
///  The same verdict over the reader and the ceiling a control names.
/// Why:
///  The section's reads are bounded by `REPORT_SCAN_CEILING`,
///  and this one is the same `statfs` the section makes,
///  so it takes the same bound rather than waiting without one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const onZfs = theCheckoutIsAZfsDatasetWith(aHostKind, ceiling, checkout);
/// ```
pub fn the_checkout_is_a_zfs_dataset_with(
    reader: HostKindRead,
    ceiling: std::time::Duration,
    checkout: &Path,
) -> bool {
    let named: PathBuf = checkout.to_path_buf();
    // What: one read of the checkout's file system kind, on a thread of its own and bounded.
    // Why: `statfs` can wait in the kernel, and a report may not.
    let kind: Option<FilesystemKind> =
        work_within(ceiling, move || return reader(named.as_path())).flatten();
    return kind == Some(FilesystemKind::Zfs);
}

/// What:
///  The release's read of one path's file system kind,
///  or nothing when `statfs` refused.
/// Why:
///  The verdict is this crate's one `statfs` reader,
///  so a file system the section cannot classify is no ZFS dataset here either.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const aHostKind = (path) => { try { return filesystemKind(path) } catch { return undefined } };
/// ```
fn a_host_kind(path: &Path) -> Option<FilesystemKind> {
    return filesystem_kind(path).ok();
}

/// Filesystem section controls stay out of the release executable.
#[cfg(test)]
#[path = "doctor_filesystem_tests.rs"]
mod tests;
