//! What:
//!  The checkout record the route's boot gate reads:
//!  its root-owned path,
//!  whether a record stands there,
//!  the checkout it names and the dataset,
//!  GUID,
//!  pool and container it records for that checkout,
//!  and the words a person types where it is not there.
//! Why:
//!  the boot gate's `mount-path-descendant` unit places a nested dataset only under a checkout the record names,
//!  so a record taken away is a boot that mounts nothing,
//!  and the guest run of 2026-12-04 found that no line of the report read it
//!  (`package/git-policy/cli/doc/doctor-s-route-report-on-the-checkout-the-pages-migration-made-2026-12-04.md`,
//!  "the-record-is-taken-away";
//!  `doc/planning/cli-git-zfs-root-modes-in-the-one-wrapper-executable-design.md`,
//!  "`--checkout` on two modes";
//!  the owner's choice 6 of `doc/decision/cli-git-zfs-root-modes-the-eleven-choices-of-the-one-program-design.md`,
//!  and the session's determination of 2026-12-07T05:16:33-05:00 in
//!  `doc/decision/owner-answers-of-2026-11-29-the-zram-rule-mvm-backends-the-old-nvme-and-memory-tests.md`).
//!  The record's own reader decides the three states,
//!  so a file that is not the record stays unknown with the reader's reason
//!  and is never reported as a record nobody wrote:
//!  reporting it as absent would send a person to the recording command with a file standing in the way.
//!  The command a missing record carries is spelled from the install path and
//!  the mode words this build's own grammar answers,
//!  with the checkout quoted the way a shell reads a word back,
//!  so the line a person copies is the command this build accepts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const outcome = checkCheckoutRecord(facts); // pass | finding(path) | unknown(reason)
//! ```

use super::check_outcome::{
    CheckOutcome,
    finding,
    pass,
    unknown,
};
/// The command a person types where no record stands,
/// spelled by the folder that owns the root modes' own words.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::handler_mode_words::the_words_to_record;
/// The record's own five facts,
/// as the reader of the record's file answers them.
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::record_checkout_mode_record::RecordedCheckout;
/// An owned path.
use std::path::PathBuf;

/// What:
///  Everything this line reads:
///  the record's root-owned path,
///  the checkout the route's layout names,
///  which the words to type record,
///  and what a read of the record's file answered.
/// Why:
///  the path and the layout's checkout are the two names a person acts on,
///  so they travel beside the reading rather than inside it:
///  a record that is not there names no checkout of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const facts = { path: '/var/lib/…/git-worktree-clone-checkout.json', checkout: '/home/user/Monochromatic', reading: { kind: 'recorded', record } };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct CheckoutRecordFacts {
    /// The record's root-owned path,
    /// which the report prints and a person opens.
    pub path: PathBuf,
    /// The checkout this route serves,
    /// as the handler's configuration names it,
    /// which the recording command writes.
    pub checkout: PathBuf,
    /// What the record's reader answered.
    pub reading: TheRecordAtThePath,
}

/// What:
///  What a read of the record's path answered:
///  one record,
///  nothing at the path,
///  or the reason the path is not the record this route writes.
/// Why:
///  a missing record is a finding a person records,
///  and a file that is not the record is a fact nobody could read,
///  which has to stay unknown rather than reported as missing
///  (`AGENTS.md` rule `WDQ`;
///  `super::check_outcome`,
///  the three states).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type TheRecordAtThePath = { kind: 'recorded', record } | { kind: 'absent' } | { kind: 'unreadable', why };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum TheRecordAtThePath {
    /// The record as its own reader read it.
    Recorded(RecordedCheckout),
    /// Nothing stands at the record's path.
    Absent,
    /// The path holds a file that is not the record this route writes,
    /// or it could not be read at all,
    /// with the reader's own reason.
    Unreadable {
        /// Why the read gave no record.
        why: String,
    },
}

/// What:
///  What the checkout record answers:
///  a pass carrying the path and the checkout it names,
///  a finding at the path with the command that records it,
///  or unknown with the reader's reason.
/// Why:
///  the owner asks `doctor` to print this record,
///  so the line must let a person read what the boot gate will serve and,
///  where nothing is recorded,
///  type one command that settles it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const outcome = checkCheckoutRecord(facts); // pass | finding(path) | unknown(reason)
/// ```
pub fn check_checkout_record(facts: &CheckoutRecordFacts) -> CheckOutcome {
    // What:     the path as the report prints it, which every state of the line names.
    // Why:      A person needs the file's own name whichever of the three states the line answers.
    let path: String = facts.path.display().to_string();
    return match &facts.reading {
        TheRecordAtThePath::Recorded(record) => {
            // What:         the pass, carrying every fact the record holds and saying what a pass proves.
            // Why:          this line reads a file and nothing else, so it must not read as a record that matches:
            //               the boot's nested-dataset unit is where the record is compared with the kernel and with the
            //               configuration, and it refuses by name when they disagree.
            pass(format!(
                "{path} is there and names the checkout {}, whose dataset is `{}` with GUID {}, in pool `{}`, beside container `{}`; nothing here compares the record with the kernel or with the configuration: the boot's nested-dataset unit does, refusing by name, and it mounts the datasets nested under the checkout, never the checkout's own dataset",
                record.checkout.display(),
                record.dataset,
                record.guid,
                record.pool,
                record.container
            ))
        }
        TheRecordAtThePath::Absent => {
            // What:         the finding at the record's path, carrying the one command that writes it.
            // Why:          A boot with no record mounts no nested dataset, and the line a person copies must be the command this build accepts.
            finding(
                path.clone(),
                format!(
                    "no record stands there, so the boot's nested-dataset unit refuses with `no-recorded-checkout` and no nested dataset is mounted at boot; record this checkout as root with `{}`",
                    the_words_to_record(facts.checkout.as_path())
                ),
            )
        }
        // What:     the unknown, carrying the reader's own reason and the checkout it left unproved.
        // Why:      A file that is not this route's record is not a record nobody wrote, and a person needs the reason to settle it.
        TheRecordAtThePath::Unreadable {
            why,
        } => unknown(format!(
            "{path} could not be read as the record this route writes ({why}), so the checkout the boot gate serves is unproved"
        )),
    };
}

/// Controls stay out of the release executable.
#[cfg(test)]
#[path = "checkout_record_checks_tests.rs"]
mod tests;
