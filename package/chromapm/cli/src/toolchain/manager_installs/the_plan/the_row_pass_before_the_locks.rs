//! What:
//! The row pass of a retirement plan:
//! every held record's entries are judged against this scope's rows
//! and what this run installed or failed,
//! before any known lock or manager is asked.
//! Why:
//! A run first needs to know whether its own record has any entry the row pass hands on;
//! only then does it ask other folders for their records and locks.
//! The row pass itself reads no file and starts no program.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-row-pass-before-the-locks.ts
//! export function thePlanBeforeTheLocks(ctx, held, thisRun): [Plan, Judged[]]
//! export function aJudgedEntryStands(ctx, held, thisRun): boolean
//! ```

/// Imports the sorted map the plan's records hold.
use std::collections::BTreeMap;
/// Imports the path types a scope,
/// an entry and a record root are held by.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Context` from `super::super::super::context`.
use super::super::super::context::Context;
/// Imports the folder record's question whether another folder is already recorded.
use super::super::super::installed_folders::the_record_lists_this_folder;
/// Imports `LockedTool` from `super::super::super::model`.
use super::super::super::model::LockedTool;
/// Imports the entry and record types and the physical path helper.
use super::super::the_record::{
    Entry,
    HeldRecord,
    Record,
    physical_path,
};
/// Imports the sentence for a failed row install.
use super::super::the_sentences::{
    the_held_sentence,
    the_install_is_not_this_tools_sentence,
    the_install_the_row_asks_for,
    the_record_waits_for_install_sentence,
    the_replacement_needs_install_sentence,
    the_row_moved_sentence,
};
/// Imports what the plan's judgement pass reads.
use super::the_entries_it_judges::{
    Judged,
    Slot,
    the_row_of,
    this_run_failed_it,
    this_run_installed_it,
};
/// Imports the held-root questions.
use super::the_held_root_naming_scope::{
    the_held_root_naming_scope,
    the_held_roots,
};
/// Imports this run's installs and the row questions.
use super::the_row_that_still_asks::{
    ThisRun,
    the_entry_brought_to,
    the_lock_still_asks,
};
/// Imports why an entry is judged and the plan the pass fills.
use super::what_the_plan_is_made_of::{
    Plan,
    RemovalBecause,
};

/// What:
/// Whether an entry names another scope than the record that holds it,
/// either another held record or a folder the folder record lists.
/// Why:
/// An entry copied from another scope stays untouched in this record,
/// while one whose scope names no known folder is judged here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function entryBelongsToAnotherScope(ctx, scopeText, naming, roots, rootTexts, index): boolean {
///   if (naming !== undefined && roots[naming] === roots[index]) return false;
///   return naming !== undefined || theRecordListsThisFolder(ctx.scope.stateDir, scopeText);
/// }
/// ```
fn entry_belongs_to_another_scope(
    ctx: &Context,
    scope_text: &str,
    naming: Option<usize>,
    roots: &[PathBuf],
    index: usize,
) -> bool {
    if naming.is_some_and(|found| return roots[found] == roots[index]) {
        return false;
    }
    if naming.is_some() {
        return true;
    }
    return the_record_lists_this_folder(&ctx.scope.state_dir, Path::new(scope_text));
}

/// What:
/// Builds the plan's records and the entries that still need a lock or manager,
/// without reading any lock or record of another folder.
/// Why:
/// The caller can learn whether any entry needs judging before paying for other folders;
/// an empty list means the plan is finished and changes nothing.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePlanBeforeTheLocks(ctx, held, thisRun): [Plan, Judged[]]
/// ```
pub(super) fn the_plan_before_the_locks(
    ctx: &Context,
    held: &[HeldRecord],
    this_run: Option<ThisRun<'_>>,
) -> (Plan, Vec<Judged>) {
    let (roots, root_texts): (Vec<PathBuf>, Vec<String>) = the_held_roots(held);
    let own_root: PathBuf = physical_path(&ctx.scope.root);
    let mut plan: Plan = Plan::default();
    let mut judged: Vec<Judged> = Vec::new();
    for (index, one) in held.iter().enumerate() {
        let is_own_record: bool = roots[index] == own_root;
        let mut installs: BTreeMap<String, Entry> = BTreeMap::new();
        let mut superseded: Vec<Entry> = Vec::new();
        for (id, entry) in &one.record.installs {
            let naming = the_held_root_naming_scope(&entry.scope, &roots, &root_texts);
            if entry_belongs_to_another_scope(ctx, &entry.scope, naming, &roots, index) {
                // What: an entry another scope wrote is carried through untouched here.
                // Why: a record copied into a new worktree still names the checkout's installs,
                //  and erasing them would erase the only memory of those installs.
                installs.insert(id.clone(), entry.clone());
                continue;
            }
            if naming.is_none() {
                judged.push(Judged {
                    file: one.file.clone(),
                    slot: Slot::Installs,
                    entry: entry.clone(),
                    because: RemovalBecause::RowLeft,
                    own: false,
                });
                continue;
            }
            let Some(row) = the_row_of(ctx, id, is_own_record) else {
                judged.push(Judged {
                    file: one.file.clone(),
                    slot: Slot::Installs,
                    entry: entry.clone(),
                    because: RemovalBecause::RowLeft,
                    own: is_own_record,
                });
                continue;
            };
            if the_lock_still_asks(row, entry) {
                // What: the row still asks for this install, so it stays; only an install this run made
                //  brings the record to the row's new version.
                // Why: a row whose version moved has not left, and a record renewed while the install failed would
                //  claim a version the manager does not hold, while one renewed for a version this tool never
                //  installed would claim an install a person made.
                if this_run_failed_it(this_run, id) {
                    plan.left.push(the_held_sentence(
                        entry,
                        "this run's install of its row failed, so what is there is not removed this time",
                    ));
                    installs.insert(id.clone(), entry.clone());
                    continue;
                }
                let brought: Entry = the_entry_brought_to(entry, row);
                if this_run.is_none() {
                    if brought != *entry {
                        plan.left
                            .push(the_record_waits_for_install_sentence(entry, &brought));
                    }
                    installs.insert(id.clone(), entry.clone());
                    continue;
                }
                if !this_run_installed_it(this_run, id) {
                    if brought != *entry {
                        plan.left
                            .push(the_install_is_not_this_tools_sentence(entry, &brought));
                    }
                    installs.insert(id.clone(), entry.clone());
                    continue;
                }
                if brought != *entry {
                    plan.left.push(the_row_moved_sentence(entry, &brought));
                }
                installs.insert(id.clone(), brought);
                continue;
            }
            // What: the row is still declared and now asks for another install, so this one is superseded.
            // Why: removing it before the new install succeeded would leave the row with nothing,
            //  and `prune` installs nothing, so it has no proof either.
            if this_run_failed_it(this_run, id) {
                plan.left.push(the_held_sentence(
                    entry,
                    "this run's install of its row failed, so what is there is not removed this time",
                ));
                installs.insert(id.clone(), entry.clone());
                continue;
            }
            if this_run.is_none() {
                plan.left
                    .push(the_replacement_needs_install_sentence(entry, row));
                installs.insert(id.clone(), entry.clone());
                continue;
            }
            if !this_run_installed_it(this_run, id) {
                plan.left.push(the_install_is_not_this_tools_sentence(
                    entry,
                    &the_entry_brought_to(entry, row),
                ));
                installs.insert(id.clone(), entry.clone());
                continue;
            }
            judged.push(Judged {
                file: one.file.clone(),
                slot: Slot::Installs,
                entry: entry.clone(),
                because: RemovalBecause::Replaced {
                    now: the_install_the_row_asks_for(row),
                },
                own: is_own_record,
            });
        }
        for entry in &one.record.superseded {
            let naming = the_held_root_naming_scope(&entry.scope, &roots, &root_texts);
            if entry_belongs_to_another_scope(ctx, &entry.scope, naming, &roots, index) {
                superseded.push(entry.clone());
                continue;
            }
            if naming.is_none() {
                judged.push(Judged {
                    file: one.file.clone(),
                    slot: Slot::Superseded,
                    entry: entry.clone(),
                    because: RemovalBecause::RowLeft,
                    own: false,
                });
                continue;
            }
            let asking: Option<&LockedTool> = the_row_of(ctx, &entry.id, is_own_record);
            if asking.is_some_and(|asks| return the_lock_still_asks(asks, entry)) {
                // The row asks for this install again, so the record's current entry is the one that speaks for it.
                continue;
            }
            judged.push(Judged {
                file: one.file.clone(),
                slot: Slot::Superseded,
                entry: entry.clone(),
                because: match asking {
                    Some(asks) => RemovalBecause::Replaced {
                        now: the_install_the_row_asks_for(asks),
                    },
                    None => RemovalBecause::RowLeft,
                },
                own: is_own_record,
            });
        }
        plan.held.push(HeldRecord {
            file: one.file.clone(),
            root: one.root.clone(),
            record: Record {
                installs,
                superseded,
            },
        });
    }
    return (plan, judged);
}

/// What:
/// Whether `held` has an entry the row pass hands to the locks or manager.
/// Why:
/// The caller reads other folders' records and locks only when this is true.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aJudgedEntryStands(ctx, held, thisRun): boolean
/// ```
pub(in crate::toolchain::manager_installs) fn a_judged_entry_stands(
    ctx: &Context,
    held: &[HeldRecord],
    this_run: Option<ThisRun<'_>>,
) -> bool {
    let (_plan, judged): (Plan, Vec<Judged>) = the_plan_before_the_locks(ctx, held, this_run);
    return !judged.is_empty();
}
