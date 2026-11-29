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
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ManagerAnswer = { kind: 'absent' } | { kind: 'listed'; version: string } | { kind: 'cannot-ask'; why: string };
//! type Plan = { kept: Record; removals: Entry[]; left: string[]; forgotten: string[] };
//! export function planTheRetirement(ctx: Context, record: Record, failedIds: string[], extraLocks: string[]): Plan;  // throws
//! export function leftovers(ctx: Context): Preview;  // throws
//! ```

/// Imports the sorted map the plan holds.
use std::collections::BTreeMap;
/// Imports `PathBuf` from `std::path`.
use std::path::PathBuf;

/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports `RunOutcome` and `RunRequest` from `super::super::runner`.
use super::super::runner::{
    RunOutcome,
    RunRequest,
};
/// Imports `find_bin_under` from `super::super::layout`.
use super::super::layout::find_bin_under;
/// Imports `LockedTool` from `super::super::model`.
use super::super::model::LockedTool;
/// Imports `package_name` from `super::super::observe`.
use super::super::observe::{
    compared_with_lock,
    package_name,
};
/// Imports what this module uses from `super::super::parse_output`.
use super::super::parse_output::{
    global_pnpm_versions,
    parse_bin_list,
    parse_uv_tool_list,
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
/// and the file the record lives in.
use super::the_record::{
    Entry,
    Manager,
    Record,
    read_record,
    record_file,
};
/// Imports the sentences for what stays and what left.
use super::the_sentences::{
    the_changed_sentence,
    the_forgotten_sentence,
    the_held_sentence,
    the_lean_retires_it_sentence,
    the_lock_names_it_sentence,
    the_removal_sentence,
    the_row_moved_sentence,
    the_unasked_sentence,
};
/// Imports what the known locks still name.
use super::what_the_known_locks_name::{
    NamedInstalls,
    named_installs,
};

/// What a manager answered when it was asked what it holds for one recorded install.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type ManagerAnswer = { kind: 'absent' } | { kind: 'listed'; version: string } | { kind: 'cannot-ask'; why: string };
/// ```
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ManagerAnswer {
    /// The manager lists nothing under that name.
    Absent,
    /// The manager lists it at this version (for rustup,
    /// at this channel).
    Listed {
        /// The version text the manager printed.
        version: String,
    },
    /// The manager could not be asked,
    /// so nothing is known and nothing is removed.
    CannotAsk {
        /// The program's own words,
        /// or the sentence naming what is missing.
        why: String,
    },
}

/// What the retirement plans to do with the recorded installs:
/// the entries it keeps,
/// the entries it removes,
/// and one sentence per entry it leaves,
/// including the ones it only forgets.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Plan = { kept: Record; removals: Entry[]; left: string[]; forgotten: string[] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Plan {
    /// The record after the run,
    /// which is what a real run writes back and a dry run does not.
    pub kept: Record,
    /// The entries whose manager install is there and is this tool's to remove.
    pub removals: Vec<Entry>,
    /// One sentence per entry that stays,
    /// saying what it is and why nothing was removed.
    pub left: Vec<String>,
    /// One sentence per entry the manager no longer lists at all,
    /// which is only forgotten.
    pub forgotten: Vec<String>,
}

/// What `list` prints about the record:
/// one line per install the next `install` would remove,
/// and whether that makes the scope drift.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Preview = { lines: string[]; drifted: boolean };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Preview {
    /// The lines,
    /// one per recorded install the lock no longer asks for and the manager still lists.
    pub lines: Vec<String>,
    /// Whether any such install is still there.
    pub drifted: bool,
}

/// What:
/// The program this manager is run as,
/// from the toolchain when a row still declares it,
/// else from its own folder,
/// else by the name `PATH` resolves.
/// Why:
/// The row that installed a package may itself have left the lock,
/// and the manager is still on the machine:
/// the removal question is the manager's to answer wherever it is.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theManagerProgram(ctx: Context, manager: Manager): string
/// ```
pub(super) fn the_manager_program_of(
    ctx: &Context,
    manager: Manager,
) -> String {
    let name: &str = manager.program();
    if let Some(found) = ctx.find_bin_of(name, name, &[]) {
        return found.to_string_lossy().to_string();
    }
    // What: the `bin` CLI's own folder,
    //  which is where its route installs it when no row declares the `bin` tool itself.
    // Why: a plan need not declare `bin`,
    //  so the folder is searched before the name is left to `PATH`.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (manager === 'bin' && findBinUnder(ctx.scope.toolchain_bin_dir, name)) return found;
    // ```
    if manager == Manager::Bin
        && let Some(found) = find_bin_under(&ctx.scope.toolchain_bin_dir, name)
    {
        return found.to_string_lossy().to_string();
    }
    return name.to_string();
}

/// What:
/// `pnpm remove --global <package>`,
/// run with the pnpm environment so the removal reads the same store the install wrote.
/// Why:
/// pnpm resolves its global store from `PNPM_HOME`,
/// which this scope sets from its own home,
/// so the removal has to be given the same environment the install was.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function thePnpmRemoval(ctx: Context, program: string, entry: Entry): RunRequest
/// ```
pub(super) fn the_pnpm_removal(
    ctx: &Context,
    program: &str,
    entry: &Entry,
) -> RunRequest {
    return ctx.pnpm_request(program, &["remove", "--global", &entry.package]);
}

/// What:
/// What the manager lists for one recorded install.
/// Why:
/// The record says what this tool installed,
/// and only the manager can say what is there now;
/// an answer this tool cannot get proves nothing,
/// so it is reported as a question that could not be asked.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function askTheManager(ctx: Context, entry: Entry): ManagerAnswer
/// ```
pub fn ask_the_manager(
    ctx: &Context,
    entry: &Entry,
) -> ManagerAnswer {
    let program: String = the_manager_program_of(ctx, entry.manager);
    let outcome: RunOutcome = match entry.manager {
        Manager::Pnpm => ctx.run(&ctx.pnpm_request(
            &program,
            &["list", "--global", "--depth=0", "--json"],
        )),
        Manager::Uv => ctx.run(&ctx.request(&program, &["tool", "list"])),
        Manager::Rustup => ctx.run(&ctx.rustup_query(&[
            "which",
            "--toolchain",
            &entry.package,
            "rustc",
        ])),
        Manager::Bin => {
            let mut request: RunRequest = ctx.request(&program, &["list"]);
            let mut env: BTreeMap<String, String> = ctx.path_env();
            env.insert(
                "BIN_CONFIG".to_string(),
                ctx.scope.bin_config_file.to_string_lossy().to_string(),
            );
            request.env = Some(env);
            ctx.run(&request)
        }
    };
    return the_answer_from(entry, &outcome);
}

/// What:
/// The answer one listing gave,
/// read the way the route's own observer reads it.
/// Why:
/// The removal is verified with the same reading the install was verified with,
/// so a listing this tool cannot read never counts as "gone".
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theAnswerFrom(entry: Entry, outcome: RunOutcome): ManagerAnswer
/// ```
fn the_answer_from(
    entry: &Entry,
    outcome: &RunOutcome,
) -> ManagerAnswer {
    if entry.manager == Manager::Rustup {
        if outcome.succeeded() {
            return ManagerAnswer::Listed {
                version: entry.package.clone(),
            };
        }
        return ManagerAnswer::Absent;
    }
    if !outcome.succeeded() {
        return ManagerAnswer::CannotAsk {
            why: if outcome.stderr.trim().is_empty() {
                format!("{} exited with status {}", entry.manager.program(), outcome.code)
            } else {
                format!(
                    "{} exited with status {}: {}",
                    entry.manager.program(),
                    outcome.code,
                    outcome.stderr.trim()
                )
            },
        };
    }
    let listed: BTreeMap<String, String> = match entry.manager {
        Manager::Pnpm => match serde_json::from_str(&outcome.stdout) {
            Ok(parsed) => global_pnpm_versions(&parsed),
            // Not JSON: the listing named nothing this tool can read, which is the answer "absent".
            Err(_) => BTreeMap::new(),
        },
        Manager::Uv => parse_uv_tool_list(&outcome.stdout),
        Manager::Bin => parse_bin_list(&outcome.stdout),
        Manager::Rustup => BTreeMap::new(),
    };
    let key: String = match entry.manager {
        // A uv tool is keyed by its package name with `-` turned into `_`.
        Manager::Uv => entry.package.replace('-', "_"),
        Manager::Pnpm => entry.package.clone(),
        // The `bin` CLI lists its programs by file name.
        Manager::Bin | Manager::Rustup => entry.programs.first().cloned().unwrap_or_default(),
    };
    return match listed.get(&key) {
        Some(version) => ManagerAnswer::Listed {
            version: version.clone(),
        },
        None => ManagerAnswer::Absent,
    };
}

/// What:
/// Whether a row of this scope's lock still asks this tool to install what the entry records.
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
        // A rustup row names a channel, which the daily update moves; the row still asks for a toolchain through
        // rustup, and the `bin` CLI's programs are what its entry names.
        Manager::Rustup | Manager::Bin => true,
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
/// The plan for one scope:
/// the entries to keep,
/// the entries to remove,
/// and the sentences for what stays.
/// Why:
/// The record and the lock decide most of it:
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
/// export function planTheRetirement(ctx: Context, record: Record, failedIds: string[], extraLocks: string[]): Plan  // throws
/// ```
pub fn plan_the_retirement(
    ctx: &Context,
    record: &Record,
    failed_ids: &[String],
    extra_locks: &[PathBuf],
) -> Result<Plan, ToolchainError> {
    let mut plan: Plan = Plan::default();
    // The scope root as the record spells it, which is how an entry of a copied record is told from one of this scope's.
    let own_scope: String = ctx.scope.root.to_string_lossy().to_string();
    let mut stale: Vec<&Entry> = Vec::new();
    for (id, entry) in record {
        if entry.scope != own_scope {
            // A worktree made from another checkout starts with that checkout's record, `.cache` included; that
            // entry's install was asked for by that checkout's lock, so it leaves this scope's record unjudged.
            continue;
        }
        let asking: Option<&LockedTool> = ctx
            .tools
            .iter()
            .find(|tool| return the_lock_still_asks(tool, entry));
        let Some(tool) = asking else {
            stale.push(entry);
            continue;
        };
        // What: the row still asks for this install, so it stays; only an install this run succeeded at brings the
        //  record to the row's new version.
        // Why: a row whose version moved has not left, and a record left naming the old version would be the
        //  question a later run asks a manager about an install nothing asks for; but a record renewed while the
        //  install failed would claim a version the manager does not hold, and a later run would read the manager's
        //  older install as somebody else's and keep it forever.
        if failed_ids.iter().any(|failed| return failed == id) {
            plan.left.push(the_held_sentence(
                entry,
                "this run's install of its row failed, so what is there is not removed this time",
            ));
            plan.kept.insert(id.clone(), entry.clone());
            continue;
        }
        let brought: Entry = the_entry_brought_to(entry, tool);
        if brought != *entry {
            plan.left.push(the_row_moved_sentence(entry, &brought));
        }
        plan.kept.insert(id.clone(), brought);
    }
    if stale.is_empty() {
        return Ok(plan);
    }
    // What: every lock that says whether anyone still wants one of these installs, read once.
    // Why: the same list the version cleanup reads, so a version one command keeps is an install the other keeps.
    let locks: KnownLocks = known_locks(ctx.scope, ctx.runner, extra_locks)?;
    let named: NamedInstalls = named_installs(&locks)?;
    for entry in stale {
        if let Some(lock) = named.naming(entry) {
            plan.kept.insert(entry.id.clone(), entry.clone());
            plan.left.push(the_lock_names_it_sentence(entry, lock));
            continue;
        }
        if entry.manager == Manager::Rustup && is_a_dated_nightly(&entry.package) {
            // What: a dated nightly's record is forgotten and the toolchain is left in place.
            // Why: `cargo-shadow lean` owns that retirement, and its test is stricter than a lock, so this crate
            //  must not uninstall what another command keeps.
            plan.forgotten.push(the_lean_retires_it_sentence(entry));
            continue;
        }
        match ask_the_manager(ctx, entry) {
            ManagerAnswer::Absent => {
                plan.forgotten.push(the_forgotten_sentence(entry));
            }
            ManagerAnswer::Listed {
                version,
            } => {
                if version_matches(&version, &entry.version) {
                    plan.removals.push(entry.clone());
                } else {
                    plan.left.push(the_changed_sentence(entry, &version));
                }
            }
            ManagerAnswer::CannotAsk {
                why,
            } => {
                // What: the entry stays in the record when the manager could not be asked.
                // Why: a question that did not answer proves nothing about what is installed,
                //  so the install is not removed and the next run asks the same question again.
                //
                // In TS you'd write (pseudocode):
                // ```ts
                // plan.kept.set(id, entry); plan.left.push(theUnaskedSentence(entry, why));
                // ```
                plan.kept.insert(entry.id.clone(), entry.clone());
                plan.left.push(the_unasked_sentence(entry, &why));
            }
        }
    }
    return Ok(plan);
}

/// What:
/// What `list` prints about the record:
/// one line per install the next `install` would remove,
/// the lines for what it would leave,
/// and nothing written.
/// Why:
/// `list` read every tool in sync while a removed row's package was still first on `PATH` (issue 6687),
/// so it now names what the lock no longer asks for and says what would take it away,
/// and it says what `install` would say about what stays,
/// because the two read one plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function leftovers(ctx: Context): Preview  // throws
/// ```
pub fn leftovers(ctx: &Context) -> Result<Preview, ToolchainError> {
    let file: PathBuf = record_file(ctx);
    let (record, _unreadable): (Record, Option<String>) = read_record(&file);
    let plan: Plan = plan_the_retirement(ctx, &record, &[], &[])?;
    let mut preview: Preview = Preview::default();
    for entry in &plan.removals {
        preview.lines.push(format!(
            "the lock no longer asks for this, and `install` removes it: {}",
            the_removal_sentence(entry, false)
        ));
    }
    for sentence in plan.forgotten.iter().chain(plan.left.iter()) {
        preview.lines.push(sentence.clone());
    }
    preview.drifted = !plan.removals.is_empty();
    return Ok(preview);
}
