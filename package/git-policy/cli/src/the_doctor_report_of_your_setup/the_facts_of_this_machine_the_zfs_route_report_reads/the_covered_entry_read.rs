//! What:
//!  The checkout's covered entry as this machine answers it:
//!  one read of the entry at the checkout path and of the folder above it,
//!  the account that folder is on,
//!  and the two of them as the facts the boot protection's check judges.
//! Why:
//!  `doctor`'s `boot-protection` line answered `unknown` on every machine,
//!  because the gather handed the check a constant instead of a reading,
//!  and the line the records promise a person is the underlay entry's own verdict (`package/git-policy/cli/SPEC.md`,
//!  "The ZFS route's checks";
//!  `doc/runbook/zfs-checkout-migration-and-boot-setup.md`,
//!  "Protect the covered entry").
//!  The read and the verdict are the boot's own:
//!  `the_dataset_the_checkout_sits_on` reads the entry with two `statx(2)` calls and compares it with the account its parent folder is on,
//!  so the report and the gate a boot takes say one thing.
//!  The account is the folder above the checkout's,
//!  because the design's measured condition is that the entry is that account's,
//!  and every folder above it is one the account cannot write (`SPEC.md`,
//!  "The checkout's covered entry verified before the first attach").
//!  This process's own account is the wrong question:
//!  `doctor` reports a machine it did not necessarily start on,
//!  and a run as root would report a correctly owned entry as another account's.
//!  Nothing here writes anything,
//!  and nothing here needs root:
//!  two `statx(2)` calls and one folder's owner are all the read takes,
//!  and it opens no file,
//!  asks the pool nothing and opens no `/dev/zfs`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const facts = theCoveredEntryRead({ checkout, entry, account: theRequiredOwner(checkout), unread });
//! ```

/// The report line one failed read answers.
use super::the_unknown_a_failed_read_answers::the_unknown_of;
/// What the checkout's covered entry answered,
/// and the account the route requires it to belong to.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::boot_protection_checks::BootProtectionFacts;
/// One check's stable name,
/// and the report line a failed read leaves in its place.
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::check_outcome::{
    Check,
    CheckReport,
};
/// The kernel's facts about the entry,
/// why a read of it was refused,
/// and the read the gather takes.
use crate::the_programs_a_machine_start_runs_and_the_dataset_it_reads::the_dataset_the_checkout_sits_on::underlay_entry_read::{
    CoveredEntryFacts,
    EntryReadRefusal,
    EntryReader,
};
/// Why the account the folder above the checkout is on could not be read.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_probe_refusals::ProbeRefusal;
/// The checkout's path,
/// which the entry is read at.
use std::path::Path;

/// What:
///  The account this file names when the folder above the checkout could not be read.
/// Why:
///  `BootProtectionFacts` carries an account,
///  and this file must answer one value of it even when no account was read.
///  The check compares the account it is handed with the entry's own,
///  and this number is one no file carries,
///  so that comparison would answer an owner finding nobody should read;
///  the route section prints the unknown this file recorded in `unread` in that line's place instead,
///  so a person never reads a finding about the account nobody read,
///  and a reader of the value cannot mistake it for an account someone named.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const NO_ACCOUNT_WAS_READ = 4294967295; // above every uid a file can carry
/// ```
const NO_ACCOUNT_WAS_READ: u32 = u32::MAX;

/// What:
///  Everything one read of the covered entry takes:
///  the checkout's path,
///  the kernel's read of the entry and its parent,
///  the account the folder above the checkout is on,
///  or the refusal of that read,
///  and the unknown reports a failed read leaves.
/// Why:
///  The path is the one the route's layout names,
///  the read is a seam a control states,
///  and the account is handed in rather than read here,
///  so the caller that knows how the route finds it is the one that asks:
///  `crate::extra_working_folders_for_one_project::printing_the_zfs_route_section_from_one_gather_of_facts::the_machines_route_facts` reads it through `the_required_owner`,
///  which is the boot's own answer.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheCoveredEntryRead = { checkout, entry, account: number | refusal, unread };
/// ```
pub(crate) struct TheCoveredEntryRead<'a> {
    /// The checkout's path,
    /// which is the entry the protection covers.
    pub checkout: &'a Path,
    /// The kernel's answers about the entry and its parent,
    /// which a control states and the release reads.
    pub entry: &'a dyn EntryReader,
    /// The account the folder holding the checkout is on,
    /// or the refusal of that read.
    pub account: Result<u32, ProbeRefusal>,
    /// The unknown reports a read of this file leaves,
    /// which stand in the check's line's place.
    pub unread: &'a mut Vec<CheckReport>,
}

/// What:
///  The checkout's covered entry as the boot's own check judges it:
///  one reading of the entry and the account it must belong to.
/// Why:
///  One body answers both halves,
///  so a control drives the same code a release runs,
///  and no second reading of the path can disagree with the value the check compares.
///  This route's caller reads the account of the folder above the checkout before the entry,
///  and hands that account in,
///  so the entry is read here after it,
///  and a refused account is the line's words even where the entry read also refuses.
///  The sweep reads the entry before the account,
///  so an entry nobody can stat is what the sweep reports,
///  and an account the sweep cannot read stops it only once the entry was read.
///  A folder above the checkout that cannot be read leaves an unknown in `unread` in that refusal's own words,
///  which the route section prints in the check's line's place:
///  an account nobody read must not be guessed,
///  because a guessed one would report a correctly owned entry as another account's.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = theCoveredEntryRead({ checkout, entry, account, unread }); // { entry, wantedOwner }
/// ```
pub(crate) fn the_covered_entry_read(reads: TheCoveredEntryRead<'_>) -> BootProtectionFacts {
    // What:     the kernel's answer about the entry at the checkout path and about the folder above it.
    // Why:      The check judges this one reading, and a read that refused keeps the refusal's own words for its line.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const read = entry.read(checkout); // facts | refusal
    // ```
    let read: Result<CoveredEntryFacts, EntryReadRefusal> = reads.entry.read(reads.checkout);
    // What:     the account the entry must belong to, or the number no account carries.
    // Why:      The verdict compares the entry's owner with this one, and a folder nobody could read names no account.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // let wantedOwner: number;
    // ```
    let wanted_owner: u32 = match reads.account {
        Ok(account) => account,
        Err(refusal) => {
            // What:         the unknown the gather records for this check, in the refusal's own words.
            // Why:          A person reads which folder refused and what settles it, and the route section prints
            //               this unknown in the check's line's place.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // unread.push(theUnknownOf(Check.BootProtection, refusal.message()));
            // ```
            reads.unread.push(the_unknown_of(
                Check::BootProtection,
                refusal.message().as_str(),
            ));
            NO_ACCOUNT_WAS_READ
        }
    };
    // What:     the two halves as the one value the boot protection's check takes.
    // Why:      The check answers its own pass, finding or unknown from these, and this file judges nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { entry: read, wantedOwner };
    // ```
    return BootProtectionFacts {
        entry: read,
        wanted_owner,
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "the_covered_entry_read_tests.rs"]
mod tests;
