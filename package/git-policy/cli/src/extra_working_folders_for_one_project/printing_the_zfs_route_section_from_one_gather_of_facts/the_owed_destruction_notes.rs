//! What:
//!  The owed destructions `doctor` lists from the repository's plan folder
//!  rather than from a binding.
//! Why:
//!  A removal without force removes the binding at once while the plan stays,
//!  so the plan folder is the only place doctor can find what is still owed.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const notes = owedDestructionNotes(checkout, common, reads);
//! ```
use super::the_names_in_the_clone_record_folder::entries;
use crate::making_and_mounting_a_worktree_clone::the_receipts_and_requests_of_a_clone_mount::dataset_guid::DatasetGuid;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::holder_report::TheHoldersOfOneClone;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_reading::read_an_existing_plan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::DestructionPlan;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::HeadWord;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_facts_gathering_holders::holder_scan_words;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_facts_live_reads::LiveCloneFactsReads;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_facts_reads::CloneFactsReads;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::clone_retention_checks::AccountingFacts;
use crate::the_doctor_report_of_your_setup::the_doctor_report_of_the_zfs_route::zfs_checks_reading::Reading;
use std::path::{
    Path,
    PathBuf,
};

/// What:
///  What one owed plan's line needs from this machine:
///  the clone's size and
///  the namespaces that hold it now.
/// Why:
///  A test answers both without a pool or `/proc`,
///  and the release reads them
///  through the same live answers the clone checks use.
pub(super) trait OwedDestructionReads {
    /// The clone's accounting fields,
    /// or the read's unreadable answer.
    fn accounting_of(
        &self,
        dataset: &str,
    ) -> Reading<AccountingFacts>;

    /// The holders one scan names,
    /// or why no scan could be made.
    fn holder_scan_of(
        &self,
        dataset: &str,
        clone_guid: DatasetGuid,
        plan: &DestructionPlan,
    ) -> Result<TheHoldersOfOneClone, String>;
}

impl OwedDestructionReads for LiveCloneFactsReads {
    fn accounting_of(
        &self,
        dataset: &str,
    ) -> Reading<AccountingFacts> {
        return CloneFactsReads::accounting(self, dataset);
    }

    fn holder_scan_of(
        &self,
        dataset: &str,
        clone_guid: DatasetGuid,
        plan: &DestructionPlan,
    ) -> Result<TheHoldersOfOneClone, String> {
        return CloneFactsReads::holder_scan(
            self,
            dataset,
            clone_guid,
            Some(&plan.facts.unmount_nonce),
        );
    }
}

/// What:
///  The one diagnosis line for a destruction that is owed.
/// Why:
///  A person reading `doctor` learns the clone's name,
///  its size,
///  who holds it
///  and since when,
///  even after the removal removed the binding and the slot.
pub(super) fn the_owed_destruction_line(
    plan: &DestructionPlan,
    plan_path: &Path,
    accounting: &Reading<AccountingFacts>,
    scan: &Result<TheHoldersOfOneClone, String>,
) -> String {
    let size: String = match accounting {
        Reading::Read(facts) => match facts.used.number() {
            Some(bytes) => format!("{bytes} bytes (`used`)"),
            None => String::from("unreadable"),
        },
        Reading::Missing {
            ..
        }
        | Reading::Unreadable {
            ..
        } => String::from("unreadable"),
    };
    let holders: String = match scan {
        Ok(found) => holder_scan_words(found),
        Err(why) => format!("unknown ({why})"),
    };
    return format!(
        "the destruction of `{clone}` is owed at {path}: its folder and Git entry are gone, its size is {size}, it was owed since {started}, and it waits for: {holders}. A later command or the commit service destroys it once its last mount copy is gone, and nothing of the clone's own snapshots is destroyed before then.",
        clone = plan.facts.clone_dataset,
        path = plan_path.display(),
        started = plan.facts.started,
    );
}

/// What:
///  One diagnosis line for every destruction plan whose head is owed,
///  read from the repository's plan folder rather than from a binding.
/// Why:
///  A removal without force removes the binding at once while the plan stays,
///  so the plan folder is the only place doctor can find what is still owed.
pub(super) fn owed_destruction_notes(
    checkout: &Path,
    common: &Path,
    reads: &dyn OwedDestructionReads,
) -> Vec<String> {
    let folder: PathBuf = plans_folder(common);
    let names = match entries(checkout, folder.as_path()) {
        Ok(found) => found,
        Err(why) => return vec![format!("clone records: unknown: {why}")],
    };
    let mut notes: Vec<String> = Vec::new();
    for name in names {
        let Some(text) = name.to_str() else {
            notes.push(format!(
                "clone records: unknown: non-UTF-8 plan entry {name:?} in {folder:?}"
            ));
            continue;
        };
        let Ok(guid) = DatasetGuid::parse(text) else {
            notes.push(format!(
                "clone records: unknown: unrecognized plan entry {name:?} in {folder:?}"
            ));
            continue;
        };
        let plan: DestructionPlan = match read_an_existing_plan(common, guid) {
            Ok(Some(found)) => found,
            Ok(None) => continue,
            Err(refusal) => {
                notes.push(format!(
                    "clone records: unknown: the destruction plan {} could not be read ({})",
                    folder.join(text).display(),
                    refusal.message(folder.join(text).as_path())
                ));
                continue;
            }
        };
        if plan.head != HeadWord::Owed {
            continue;
        }
        let accounting: Reading<AccountingFacts> =
            reads.accounting_of(plan.facts.clone_dataset.as_str());
        let scan: Result<TheHoldersOfOneClone, String> =
            reads.holder_scan_of(plan.facts.clone_dataset.as_str(), guid, &plan);
        notes.push(the_owed_destruction_line(
            &plan,
            folder.join(text).as_path(),
            &accounting,
            &scan,
        ));
    }
    return notes;
}

/// A reader whose pool answer is the cache refusal,
/// so an owed plan still
/// earns its line and says the size and holders are unknown.
struct NoPoolReads {
    why: String,
}

impl OwedDestructionReads for NoPoolReads {
    fn accounting_of(
        &self,
        _dataset: &str,
    ) -> Reading<AccountingFacts> {
        return Reading::Unreadable {
            why: self.why.clone(),
        };
    }

    fn holder_scan_of(
        &self,
        _dataset: &str,
        _clone_guid: DatasetGuid,
        _plan: &DestructionPlan,
    ) -> Result<TheHoldersOfOneClone, String> {
        return Err(self.why.clone());
    }
}

/// The owed plan notes a repository gets when its cache folder could not be named.
pub(super) fn owed_plan_notes_without_cache(
    checkout: &Path,
    common: &Path,
) -> Vec<String> {
    let reads = NoPoolReads {
        why: String::from("the cache folder is unknown"),
    };
    return owed_destruction_notes(checkout, common, &reads);
}

#[cfg(test)]
#[path = "the_managed_worktrees_read_tests.rs"]
mod tests;
