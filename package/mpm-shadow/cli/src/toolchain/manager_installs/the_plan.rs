//! What:
//! The plan of a retirement:
//! which recorded installs the lock no longer asks for,
//! which of those another scope's lock still names,
//! what the manager says it still holds,
//! what therefore leaves,
//! and what stays with the reason in words.
//! Why:
//! `install` and `prune --managers` remove what the plan names,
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
//! and `prune --managers`,
//! which installs nothing,
//! passes no run at all.
//! The record is renewed only for a row this run itself installed:
//! a version a person put there is not this tool's to record,
//! and an entry that named it would be removed as this tool's on the night its row leaves
//! (the second-pass read of `0.2.7-alpha.25`, F2).
//! A known lock the run could not read keeps every entry it would otherwise judge,
//! and the run says which lock it could not read and what that kept
//! (the same read, F1).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type PlannedRemoval = { file: string; entry: Entry; because: RemovalBecause };
//! type Plan = { held: HeldRecord[]; removals: PlannedRemoval[]; left: string[]; forgotten: string[] };
//! export function planTheRetirement(ctx: Context, held: HeldRecord[], thisRun: ThisRun | undefined, extraLocks: string[]): Plan;  // throws
//! type ThisRun = { installed: string[]; failed: string[] };
//! export function leftovers(ctx: Context): Preview;  // throws
//! ```

/// What `list` prints about the records,
/// which is the same plan without the removal.
mod the_preview;
/// One entry a run judges by the locks and the manager.
mod the_entries_it_judges;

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
    leftovers,
    the_record_in,
    the_removal_of,
};

/// Imports the sorted map the plan's records hold.
use std::collections::BTreeMap;
/// Imports the path type the records are held by.
use std::path::PathBuf;

/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports `LockedTool` from `super::super::model`.
use super::super::model::LockedTool;
/// Imports what the compared text of a row is,
/// and the package it installs.
use super::super::observe::{
    compared_with_lock,
    package_name,
};
/// Imports what this module compares a listed version with.
use super::super::parse_output::{
    normalize_version,
    version_matches,
};
/// Imports the locks the retirement reads,
/// from the registry of lock files.
use super::super::worktrees::{
    KnownLocks,
    known_locks,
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
/// Imports what the plan asks a manager.
use super::the_manager_answer::{
    ManagerAnswer,
    ask_the_manager,
};
/// Imports the sentences for what stays and what left.
use super::the_sentences::{
    the_changed_sentence,
    the_install_is_not_this_tools_sentence,
    the_forgotten_sentence,
    the_held_sentence,
    the_install_the_row_asks_for,
    the_lean_retires_it_sentence,
    the_lock_declares_the_row_sentence,
    the_lock_names_it_sentence,
    the_record_waits_for_install_sentence,
    the_replacement_needs_install_sentence,
    the_row_moved_sentence,
    the_unasked_sentence,
    the_unreadable_lock_sentence,
};
/// Imports what the known locks still name.
use super::what_the_known_locks_name::{
    NamedInstalls,
    named_installs,
};

/// What:
/// Why one recorded install is judged at all,
/// which decides the sentence a removal prints.
/// Why:
/// An install whose row left and one a later install replaced are both removed,
/// but a sentence that said the lock declares no such row any more would be false for the second,
/// so the reason travels with the removal rather than being guessed from the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type RemovalBecause = { kind: 'row-left' } | { kind: 'replaced'; now: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum RemovalBecause {
    /// No row of this scope's lock declares the row the install was made for.
    RowLeft,
    /// The row is still declared and now asks for another install,
    /// which this run's install of it made.
    Replaced {
        /// What the row asks for now,
        /// in words.
        now: String,
    },
}

/// What:
/// One install the plan names for removal:
/// the record file its entry lives in,
/// the entry,
/// and why it goes.
/// Why:
/// What a manager installed is one install for the account,
/// so a removal may belong to another worktree's record,
/// and the file has to travel with the entry for the write-back.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type PlannedRemoval = { file: string; entry: Entry; because: RemovalBecause };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PlannedRemoval {
    /// The record file the entry lives in.
    pub file: PathBuf,
    /// The recorded install.
    pub entry: Entry,
    /// Why it is judged.
    pub because: RemovalBecause,
}

/// What:
/// What the retirement plans to do with the recorded installs:
/// the records as they stand after the run,
/// the entries it removes,
/// and one sentence per entry it leaves,
/// including the ones it only forgets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Plan = { held: HeldRecord[]; removals: PlannedRemoval[]; left: string[]; forgotten: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Plan {
    /// The records after the run,
    /// which is what a real run writes back and a dry run does not.
    pub held: Vec<HeldRecord>,
    /// The entries whose manager install is there and is this tool's to remove.
    pub removals: Vec<PlannedRemoval>,
    /// One sentence per entry that stays,
    /// saying what it is and why nothing was removed.
    pub left: Vec<String>,
    /// One sentence per entry the manager no longer lists at all,
    /// which is only forgotten.
    pub forgotten: Vec<String>,
    /// How many entries stay only because a known lock still names them or still declares their row,
    /// which `list`'s summary counts apart from drift.
    pub kept_by_a_lock: usize,
    /// How many entries stay only because a known lock could not be read,
    /// which is a different sentence from the one above and is counted apart.
    pub kept_unread: usize,
}

/// What `list` prints about the record:
/// one line per install the next `install` would remove,
/// the lines for what it would leave,
/// and whether that makes the scope drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Preview = { removals: string[]; stays: string[]; drifted: boolean };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Preview {
    /// The lines,
    /// one per recorded install the lock no longer asks for and the manager still lists.
    pub removals: Vec<String>,
    /// The lines for what stays and what is only forgotten,
    /// which `install` prints the same way.
    pub stays: Vec<String>,
    /// Whether any install the tool would remove is still there.
    pub drifted: bool,
    /// How many recorded installs stay only because a known lock still names them,
    /// which the summary names so `tools in sync` is not read as `nothing of the sort is installed`.
    pub kept: usize,
    /// How many recorded installs stay only because a known lock could not be read.
    pub kept_unread: usize,
}

/// What:
/// What this run's own install step did,
/// which only an install run can say.
/// Why:
/// Two questions need it and a lock cannot answer either:
/// whether a row's new install was made, which is what lets the old one leave,
/// and whether this tool put the version there, which is what a record may be renewed on.
/// `prune --managers` and `list` pass nothing,
/// because neither installs anything.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ThisRun = { installed: string[]; failed: string[] };
/// ```
#[derive(Clone, Copy, Debug, Default, Eq, PartialEq)]
pub struct ThisRun<'a> {
    /// The rows this run's install or reconcile completed.
    pub installed: &'a [String],
    /// The rows whose install failed,
    /// which are kept whether or not they still ask for the same install.
    pub failed: &'a [String],
}

/// What:
/// Whether a row of this scope's lock still asks for the same install this entry records:
/// the same row,
/// route and package,
/// whatever version or channel it names now.
/// Why:
/// A row that still installs the same tool through the same manager is not stale,
/// whatever version or channel it names now:
/// a package row's version moves under a request that still names the package,
/// and a rustup channel that moved is the same row installing a toolchain through the same manager.
/// So its install stays even when this run's install of it failed,
/// and only a row that left,
/// or that now installs by another route or another package,
/// stops asking for the manager install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theLockStillAsks(tool: LockedTool, entry: Entry): boolean
/// ```
fn the_lock_still_asks(
    tool: &LockedTool,
    entry: &Entry,
) -> bool {
    if tool.declaration.id != entry.id || tool.declaration.route != entry.route {
        return false;
    }
    return match entry.manager {
        // The package is the tool a pnpm or uv row installs, so a row that names another package asks for
        // another install; its version may move under the same package and the row has not left.
        Manager::Pnpm | Manager::Uv => package_name(tool) == entry.package,
        // What: a rustup row asks for the channel it names now.
        // Why: a channel is a toolchain of its own, so a row that moved from `nightly-2026-11-27` to
        //  `nightly-2026-11-28` or from `1.80.0` to `1.81.0` asks for another install,
        //  and the one it left stays on the machine in no record otherwise
        //  (the second-pass read of `0.2.7-alpha.25`, F5).
        Manager::Rustup => tool.rustup_channel() == entry.package,
        // The `bin` CLI's programs are what its entry names, and one entry is decided as a whole.
        Manager::Bin => true,
    };
}

/// What:
/// The entry as the row that still asks for it names it now:
/// its recorded version,
/// and (for a rustup row) its recorded channel,
/// follow the row.
/// Why:
/// The version a later run judges is the recorded one,
/// so a record left at the version a row has moved away from would name an install nothing asks for;
/// the programs stay as they were recorded,
/// because they are what the manager installed for the row that existed then.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theEntryBroughtTo(entry: Entry, tool: LockedTool): Entry
/// ```
fn the_entry_brought_to(
    entry: &Entry,
    tool: &LockedTool,
) -> Entry {
    let mut brought: Entry = entry.clone();
    brought.version = compared_with_lock(tool).to_string();
    if entry.manager == Manager::Rustup {
        // A rustup entry's package is the channel itself, which is the text its version holds too.
        brought.package = brought.version.clone();
    }
    return brought;
}

/// What:
/// Whether the version a manager lists is the one the record names.
/// Why:
/// For a pnpm package,
/// a uv tool and a `bin` program the version is the identity,
/// so only an equal version is the install this tool made:
/// a pre-release of the recorded version is another build,
/// which a person or another program put there,
/// and it stays.
/// A rustup channel is written with a host suffix that the lock does not carry
/// (`nightly-2026-10-21-x86_64-unknown-linux-gnu` for `nightly-2026-10-21`),
/// so that one is compared with the suffix rule.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theListingIsTheRecordedOne(manager: Manager, listed: string, recorded: string): boolean {
///   if (manager === Manager.Rustup) return versionMatches(listed, recorded);
///   return normalizeVersion(listed) === normalizeVersion(recorded);
/// }
/// ```
fn the_listing_is_the_recorded_one(
    manager: Manager,
    listed: &str,
    recorded: &str,
) -> bool {
    if manager == Manager::Rustup {
        return version_matches(listed, recorded);
    }
    return normalize_version(listed) == normalize_version(recorded);
}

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
    // What: every scope root whose record this run reads, resolved, so an entry of one of them is judged from
    //  that record's own file and a copy of it elsewhere is left alone.
    // Why: two worktrees that both hold a copy of one entry would otherwise judge it twice.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const roots = held.map((record) => physicalPath(record.root));
    // ```
    let roots: Vec<PathBuf> = held
        .iter()
        .map(|one| return physical_path(&one.root))
        .collect();
    let own_root: PathBuf = physical_path(&ctx.scope.root);
    let mut plan: Plan = Plan::default();
    let mut judged: Vec<Judged> = Vec::new();
    for one in held {
        let is_own_record: bool = physical_path(&one.root) == own_root;
        let mut installs: BTreeMap<String, Entry> = BTreeMap::new();
        let mut superseded: Vec<Entry> = Vec::new();
        for (id, entry) in &one.record.installs {
            if !this_scope(&entry.scope, &one.root) {
                // What: an entry another scope wrote is judged from that scope's record when this run reads it,
                //  and carried through untouched otherwise.
                // Why: a record copied into a new worktree still names the checkout's installs,
                //  and erasing them would erase the only memory of those installs.
                if roots.iter().any(|root| return this_scope(&entry.scope, root)) {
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
                    // What: `prune --managers` and `list` install nothing, so neither can say the version the row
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
            //  and `prune --managers` installs nothing, so it has no proof either.
            if this_run_failed_it(this_run, id) {
                plan.left.push(the_held_sentence(
                    entry,
                    "this run's install of its row failed, so what is there is not removed this time",
                ));
                installs.insert(id.clone(), entry.clone());
                continue;
            }
            if this_run.is_none() {
                plan.left.push(the_replacement_needs_install_sentence(entry, row));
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
                plan.left
                    .push(the_install_is_not_this_tools_sentence(entry, &the_entry_brought_to(entry, row)));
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
            if !this_scope(&entry.scope, &one.root) {
                if roots.iter().any(|root| return this_scope(&entry.scope, root)) {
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
    let locks: KnownLocks = known_locks(ctx.scope, ctx.runner, extra_locks)?;
    let named: NamedInstalls = named_installs(&locks, ctx.host.family)?;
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
        return Ok(plan);
    }
    for one in judged {
        if let Some(lock) = named.naming(&one.entry) {
            plan.keep(&one.entry, one.slot);
            plan.left.push(the_lock_names_it_sentence(&one.entry, lock));
            plan.kept_by_a_lock += 1;
            continue;
        }
        if !one.own && named.declares_the_row(&one.entry.id).is_some() {
            plan.keep(&one.entry, one.slot);
            plan.left.push(the_lock_declares_the_row_sentence(&one.entry));
            plan.kept_by_a_lock += 1;
            continue;
        }
        if one.entry.manager == Manager::Rustup && is_a_dated_nightly(&one.entry.package) {
            // What: a dated nightly's record is forgotten and the toolchain is left in place.
            // Why: `cargo-shadow lean` owns that retirement, and its test is stricter than a lock, so this crate
            //  must not uninstall what another command keeps.
            plan.forgotten.push(the_lean_retires_it_sentence(&one.entry));
            continue;
        }
        match ask_the_manager(ctx, &one.entry) {
            ManagerAnswer::Absent => {
                plan.forgotten.push(the_forgotten_sentence(&one.entry));
            }
            ManagerAnswer::Listed {
                version,
            } => {
                if the_listing_is_the_recorded_one(one.entry.manager, &version, &one.entry.version) {
                    plan.removals.push(PlannedRemoval {
                        file: one.file,
                        entry: one.entry,
                        because: one.because,
                    });
                } else {
                    plan.left.push(the_changed_sentence(&one.entry, &version));
                }
            }
            ManagerAnswer::CannotAsk {
                why,
            } => {
                // What: the entry stays in the record when the manager could not be asked.
                // Why: a question that did not answer proves nothing about what is installed,
                //  so the install is not removed and the next run asks the same question again.
                plan.keep(&one.entry, one.slot);
                plan.left.push(the_unasked_sentence(&one.entry, &why));
            }
        }
    }
    return Ok(plan);
}
