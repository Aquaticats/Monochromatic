//! What:
//! The plan of a retirement:
//! which recorded installs the lock no longer asks for,
//! which of those another scope's lock still names,
//! what the manager says it still holds,
//! what therefore leaves,
//! and what stays with the reason in words.
//! Why:
//! `install` and `prune` remove what the plan names,
//! and `list` reads the same plan without touching anything,
//! so the decision and the words for it stand in one place and a person reading `list` sees
//! exactly what the next `install` would do.
//! A decision never rests on the record alone:
//! the known locks are asked whether anyone still wants the install,
//! and the manager is asked what it lists,
//! because a package at another version than the one this tool recorded was changed by something else since,
//! and that something else's install stays.
//! A row that is still declared but now asks for another install is the one case a lock cannot answer:
//! its old install may leave only when the run that installs the new one succeeded,
//! so an install run passes the rows it installed and the rows that failed,
//! and `prune`,
//! which installs nothing,
//! passes no run at all.
//! The record is renewed only for a row this run itself installed:
//! a version a person put there is not this tool's to record,
//! and an entry that named it would be removed as this tool's on the night its row leaves
//! (the second-pass read of `0.2.7-alpha.25`,
//! F2).
//! A known lock the run could not read keeps every entry it would otherwise judge,
//! and the run says which lock it could not read and what that kept
//! (the same read,
//! F1).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PlannedRemoval = { file: string; entry: Entry; because: RemovalBecause };
//! type Plan = { held: HeldRecord[]; removals: PlannedRemoval[]; left: string[]; forgotten: string[] };
//! export function planTheRetirement(ctx: Context, held: HeldRecord[], thisRun: ThisRun | undefined, extraLocks: string[]): Plan;  // throws
//! type ThisRun = { installed: string[]; failed: string[] };
//! export function leftovers(ctx: Context): Preview;  // throws
//! ```

/// One entry a run judges by the locks and the manager.
mod the_entries_it_judges;
/// The held record whose root names an entry's scope.
mod the_held_root_naming_scope;
/// The host tuple this run compares a rustup channel with,
/// and the line it prints when that answer could not be read.
mod the_host_tuple_it_compares_with;
/// What a run says and keeps when the host tuple could not be read.
mod the_notice_about_a_question_that_could_not_be_read;
/// What `list` prints about the records,
/// which is the same plan without the removal.
mod the_preview;
/// What this run's own install step did,
/// whether a row of this scope's lock still asks for an install,
/// and the version that row names now.
mod the_row_that_still_asks;
/// What becomes of one entry neither a lock nor `cargo-shadow lean` answered for:
/// the manager's own answer,
/// and the list of the plan it fills.
mod what_one_entry_no_lock_answered_becomes;
/// Imports the held-root questions.
use self::the_held_root_naming_scope::{
    the_held_root_naming_scope,
    the_held_roots,
};
/// What the plan is made of:
/// why an entry is judged,
/// the removal it plans,
/// and the plan itself.
mod what_the_plan_is_made_of;

/// Imports what the plan's judgement pass reads.
use self::the_entries_it_judges::{
    Judged,
    Slot,
    the_row_of,
    this_run_failed_it,
    this_run_installed_it,
};

/// Re-exports what `list` prints,
/// the sentence one planned removal reads as,
/// and the record a control reads back.
pub use self::the_preview::{
    Preview,
    leftovers,
    the_record_in,
    the_removal_of,
};
/// Re-exports this run's installs,
/// the row test,
/// and the entry brought to the row's version,
/// so callers keep importing them from `the_plan`.
pub use self::the_row_that_still_asks::{
    ThisRun,
    the_entry_brought_to,
    the_lock_still_asks,
};
/// Imports the step that asks a manager about one entry and files its answer.
use self::what_one_entry_no_lock_answered_becomes::what_one_entry_no_lock_answered_becomes;

/// Imports the sorted map the plan's records hold.
use std::collections::BTreeMap;
/// Imports the path type the records are held by.
use std::path::PathBuf;

/// Imports the host tuple,
/// what it said when it could not be read,
/// and its line.
use self::the_host_tuple_it_compares_with::{
    TheHostTupleItComparesWith,
    any_entry_needs_the_tuple,
    the_host_tuple_it_compares_with,
};
/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports `LockedTool` from `super::super::model`.
use super::super::model::LockedTool;
/// Imports the builder of the command a remedy prints.
use super::super::the_command_a_remedy_prints::the_command;
/// Imports the locks the retirement reads,
/// from the registry of lock files.
use super::super::worktrees::{
    KnownLocks,
    known_locks,
    known_locks_with_evidence,
};
/// Imports the predicate that leaves a dated nightly to `cargo-shadow lean`.
use super::a_dated_nightly_belongs_to_lean::is_a_dated_nightly;
/// Imports the entry and record types,
/// the managers,
/// and the scope test the records are read by.
use super::the_record::{
    Entry,
    HeldRecord,
    Manager,
    Record,
    physical_path,
    this_scope,
};
/// Imports the sentences for what stays and what left.
use super::the_sentences::{
    the_held_sentence,
    the_install_is_not_this_tools_sentence,
    the_install_the_row_asks_for,
    the_lean_retires_it_sentence,
    the_record_waits_for_install_sentence,
    the_replacement_needs_install_sentence,
    the_row_moved_sentence,
    the_unreadable_lock_sentence,
    the_unreadable_locks_sentences,
};
/// Imports what the known locks still name.
use super::what_the_known_locks_name::{
    NamedInstalls,
    named_installs,
};

/// Re-exports what the plan is made of,
/// so callers keep importing it from `the_plan`.
pub use self::what_the_plan_is_made_of::{
    Plan,
    PlannedRemoval,
    RemovalBecause,
};

/// What:
/// The plan for the records a run reads:
/// the entries to keep,
/// the entries to remove,
/// and the sentences for what stays.
/// Why:
/// The records and the locks decide most of it:
/// a row that still asks for its install keeps it and the record follows the row,
/// a row that left keeps an install another known lock still names,
/// and a dated nightly's retirement is `cargo-shadow lean`'s.
/// Only the entries none of those answers takes cost a manager question,
/// so a scope whose rows all still ask for their installs starts no program at all.
/// A lock that cannot be read is an error rather than an empty answer,
/// because reading it as naming nothing is what would let a removal take a shared install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function planTheRetirement(ctx: Context, held: HeldRecord[], failedIds: string[] | undefined, extraLocks: string[]): Plan  // throws
/// ```
pub fn plan_the_retirement(
    ctx: &Context,
    held: &[HeldRecord],
    this_run: Option<ThisRun<'_>>,
    extra_locks: &[PathBuf],
) -> Result<Plan, ToolchainError> {
    return plan_the_retirement_with_evidence(ctx, held, this_run, extra_locks, None);
}

/// What:
/// The plan for the records a run reads,
/// using the folder record evidence it already read when it has it.
/// Why:
/// A full install read that evidence while finding the records,
/// and reading it again costs a second walk of the folder record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function planTheRetirementWithEvidence(ctx, held, thisRun, extraLocks, evidence): Plan  // throws
/// ```
pub fn plan_the_retirement_with_evidence(
    ctx: &Context,
    held: &[HeldRecord],
    this_run: Option<ThisRun<'_>>,
    extra_locks: &[PathBuf],
    evidence: Option<&super::super::installed_folders::FolderEvidence>,
) -> Result<Plan, ToolchainError> {
    // What: every scope root whose record this run reads, resolved, so an entry of one of them is judged from
    //  that record's own file and a copy of it elsewhere is left alone.
    // Why: two worktrees that both hold a copy of one entry would otherwise judge it twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const roots = held.map((record) => physicalPath(record.root));
    // ```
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
            if !naming.is_some_and(|found| return roots[found] == roots[index]) {
                // What: an entry another scope wrote is judged from that scope's record when this run reads it,
                //  and carried through untouched otherwise.
                // Why: a record copied into a new worktree still names the checkout's installs,
                //  and erasing them would erase the only memory of those installs.
                if naming.is_some() {
                    installs.insert(id.clone(), entry.clone());
                } else {
                    judged.push(Judged {
                        file: one.file.clone(),
                        slot: Slot::Installs,
                        entry: entry.clone(),
                        because: RemovalBecause::RowLeft,
                        own: false,
                    });
                }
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
                    // What: `prune` and `list` install nothing, so neither can say the version the row
                    //  now names is on the machine; the record keeps naming what the manager holds.
                    // Why: a record renewed to a version nothing installed would name an install that is not there.
                    if brought != *entry {
                        plan.left
                            .push(the_record_waits_for_install_sentence(entry, &brought));
                    }
                    installs.insert(id.clone(), entry.clone());
                    continue;
                }
                if !this_run_installed_it(this_run, id) {
                    // What: the row is at a version this run did not install, so its record keeps naming what this
                    //  tool put there and the line says where the install now comes from.
                    // Why: following the row here would make a person's own install the record's,
                    //  and a later run would remove it as this tool's.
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
                // What: the row asks for another install that was already there, so this run made nothing and the
                //  old install stays, named.
                // Why: a channel can be on the machine before this scope's run reaches it (another checkout or a
                //  person installed it), and removing the one this tool made on the strength of an install it did
                //  not make is the proof the row-move rule needs and does not have here.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // if (!thisRunInstalledIt(thisRun, id)) { plan.kept.push(theInstallIsNotThisToolsSentence(entry, theEntryBroughtTo(entry, row))); continue; }
                // ```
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
            if !naming.is_some_and(|found| return roots[found] == roots[index]) {
                if naming.is_some() {
                    superseded.push(entry.clone());
                } else {
                    judged.push(Judged {
                        file: one.file.clone(),
                        slot: Slot::Superseded,
                        entry: entry.clone(),
                        because: RemovalBecause::RowLeft,
                        own: false,
                    });
                }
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
    if judged.is_empty() {
        return Ok(plan);
    }
    let locks: KnownLocks = known_locks_with_evidence(
        ctx.scope,
        ctx.runner,
        extra_locks,
        &the_command(ctx.scope.kind, "prune", ""),
        evidence,
    )?;
    // What: the host tuple rustup resolves a channel with, asked only when this run judges a rustup entry that is
    //  not a dated nightly.
    // Why: two locks that spell one rustup toolchain two ways are one toolchain only when it is the same directory
    //  on this host, and only rustup can say which directory that is; a run that judges no such entry has no
    //  question to ask, so it costs no call, and a dated nightly keeps the recorded design that `cargo-shadow lean`
    //  owns its retirement without this tool asking rustup about it (the second-pass read of `0.2.7-alpha.27`, L4).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const rustupHost = judged.some((one) => one.entry.manager === 'rustup') ? theHostTuple(ctx) : undefined;
    // let named = namedInstalls(locks, ctx.host.family, rustupHost);
    // ```
    // What: rustup's own answer about the host tuple, and what it said when it could not be read.
    // Why: one question answers every entry this run judges and every removal's read-back, and a run that could not
    //  read the tuple decides nothing by it and says so once (the second-pass read of `0.2.7-alpha.28`, L3 and L5).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const host = theHostTupleItComparesWith(ctx, anyEntryNeedsTheTuple(judged));
    // if (host.whyNot) plan.notices.push(theLineForAQuestionThatCouldNotBeRead(host.whyNot));
    // ```
    let host: TheHostTupleItComparesWith =
        the_host_tuple_it_compares_with(ctx, any_entry_needs_the_tuple(&judged));
    // What: the one line about a question that could not be read, in the plan's notices.
    // Why: it explains why nothing was removed and is printed before any removal, which is its own file's rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // plan.notices.extend(theNoticeAboutAQuestionThatCouldNotBeRead(host.whyNot));
    // ```
    plan.notices.extend(
        self::the_notice_about_a_question_that_could_not_be_read::the_notice(
            ctx.scope.kind,
            host.why_not.as_deref(),
        ),
    );
    let named: NamedInstalls = named_installs(&locks, ctx.host.family, host.tuple.as_deref())?;
    if !named.unreadable.is_empty() {
        // What: every entry this run would have judged stays, because a lock nobody could read may ask for it.
        // Why: reading an unreadable lock as naming nothing is what would let a removal take what it protects,
        //  and a state one worktree is in must not fail a night whose installs all succeeded.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // for (const one of judged) { plan.keep(one.entry, one.slot); plan.left.push(theUnreadableLockSentence(one.entry, named.unreadable)); }
        // return plan;
        // ```
        for one in judged {
            plan.keep(&one.entry, one.slot);
            plan.left
                .push(the_unreadable_lock_sentence(&one.entry, &named.unreadable));
            plan.kept_unread += 1;
        }
        // What: the locks themselves, one to a line, when there is more than one.
        // Why: each entry's line carries the count of locks that could not be read, and a person still has to know
        //  which files they are and what repairs each; one lock already names itself in its entry's line, so this
        //  adds a line only when there are several (the second-pass read of `0.2.7-alpha.26`, L2).
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // if (named.unreadable.length > 1) plan.left.push(...theUnreadableLocksSentences(named.unreadable));
        // ```
        if named.unreadable.len() > 1 {
            plan.left
                .extend(the_unreadable_locks_sentences(&named.unreadable));
        }
        return Ok(plan);
    }
    for one in judged {
        if let Some(reason) = named.why_kept(&one.entry, one.own) {
            plan.keep(&one.entry, one.slot);
            plan.left.push(reason);
            plan.kept_by_a_lock += 1;
            continue;
        }
        if one.entry.manager == Manager::Rustup && is_a_dated_nightly(&one.entry.package) {
            // What: a dated nightly's record is forgotten and the toolchain is left in place.
            // Why: `cargo-shadow lean` owns that retirement, and its test is stricter than a lock, so this crate
            //  must not uninstall what another command keeps.
            plan.forgotten
                .push(the_lean_retires_it_sentence(&one.entry));
            continue;
        }
        // What: the last decision about this entry, which only a manager's own answer can make:
        //  the keep an unreadable host tuple costs,
        //  the forgetting of an install the manager no longer lists,
        //  the removal a listing at the recorded version proves,
        //  and the sentence any other answer leaves the entry with.
        // Why: every answer the locks could give was given above, so what is left is one question to one manager,
        //  and it stands in its own file because the plan's list is filled here and decided there.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // whatOneEntryNoLockAnsweredBecomes(plan, ctx, host.whyNot, one);
        // ```
        what_one_entry_no_lock_answered_becomes(&mut plan, ctx, host.why_not.as_deref(), one);
    }
    // What: the plan, with every entry either in a record, named for removal, or left with its sentence.
    // Why: the caller writes the records back and prints the removals, so the plan leaves here complete.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return plan;
    // ```
    return Ok(plan);
}

/// What:
/// Discover and read the locks again before a manager removes one installation.
/// Why:
/// A second checkout may have appeared or changed its mind while a manager listed packages
/// or while an earlier uninstall ran.
/// Recheck only an actual removal.
/// The rustup host tuple stays cached for this invocation.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function reasonToKeepBeforeRemoval(ctx: Context, entry: Entry, extraLocks: string[]): string | undefined
/// ```
pub(super) fn reason_to_keep_before_removal(
    ctx: &Context,
    entry: &Entry,
    extra_locks: &[PathBuf],
) -> Result<Option<String>, ToolchainError> {
    let host = the_host_tuple_it_compares_with(ctx, entry.manager == Manager::Rustup);
    let locks = known_locks(
        ctx.scope,
        ctx.runner,
        extra_locks,
        &the_command(ctx.scope.kind, "prune", ""),
    )?;
    let named = named_installs(&locks, ctx.host.family, host.tuple.as_deref())?;
    if !named.unreadable.is_empty() {
        return Ok(Some(the_unreadable_lock_sentence(entry, &named.unreadable)));
    }
    return Ok(named.why_kept(entry, this_scope(&entry.scope, &ctx.scope.root)));
}
