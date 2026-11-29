//! What:
//! The plan of a retirement:
//! which recorded installs the lock no longer asks for,
//! what the manager says it still holds,
//! what therefore leaves,
//! and what stays with the reason in words.
//! Why:
//! `install` and `prune --managers` remove what the plan names,
//! and `list` reads the same plan without touching anything,
//! so the decision and the words for it stand in one place and a person reading `list` sees
//! exactly what the next `install` would do.
//! A decision never rests on the record alone:
//! the manager is asked what it lists,
//! because a package at another version than the one this tool recorded was changed by something else since,
//! and that something else's install stays.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! type ManagerAnswer = { kind: 'absent' } | { kind: 'listed'; version: string } | { kind: 'cannot-ask'; why: string };
//! type Plan = { kept: Record; removals: Entry[]; left: string[]; forgotten: string[] };
//! export function planTheRetirement(ctx: Context, record: Record, failedIds: string[]): Plan;
//! export function leftovers(ctx: Context): Preview;
//! ```

/// Imports the sorted map the plan holds.
use std::collections::BTreeMap;
/// Imports `PathBuf` from `std::path`.
use std::path::PathBuf;

/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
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
use super::super::observe::package_name;
/// Imports what this module uses from `super::super::parse_output`.
use super::super::parse_output::{
    global_pnpm_versions,
    parse_bin_list,
    parse_uv_tool_list,
    version_matches,
};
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
    /// The manager lists it at this version (for rustup, at this channel).
    Listed {
        /// The version text the manager printed.
        version: String,
    },
    /// The manager could not be asked,
    /// so nothing is known and nothing is removed.
    CannotAsk {
        /// The program's own words, or the sentence naming what is missing.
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
/// Whether a row of the lock still asks this tool to install what the entry records.
/// Why:
/// A row that is still there and installs the same package through the same manager is not stale,
/// so its install stays even when this run's install of it failed;
/// a row that left,
/// or that now installs by another route,
/// no longer asks for the manager install.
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
        Manager::Pnpm | Manager::Uv => package_name(tool) == entry.package,
        // A rustup row names a channel, which is what the entry's package holds.
        Manager::Rustup => super::super::observe::compared_with_lock(tool) == entry.package,
        // A bin-sourced row's programs are the programs `bin remove` takes.
        Manager::Bin => true,
    };
}

/// What:
/// The line a removal prints:
/// what left,
/// the row it was installed for,
/// and why the run took it.
/// Why:
/// A person has to be able to tell a package this tool installed from one they installed themselves,
/// and the sentence names the row that asked for it and the fact that the lock asked for nothing else.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theRemovalSentence(entry: Entry, removed: boolean): string
/// ```
pub fn the_removal_sentence(
    entry: &Entry,
    removed: bool,
) -> String {
    let verb: &str = if removed { "removed" } else { "would remove" };
    return format!(
        "{verb} the {} {} {} (it was installed for the row {}, which no row of the lock declares any more)",
        entry.manager.what(),
        the_name_of_entry(entry),
        entry.version,
        entry.id
    );
}

/// What:
/// The thing a sentence names:
/// the package,
/// the channel,
/// or the programs of a `bin`-installed entry.
/// Why:
/// One sentence builder serves all four managers,
/// and the `bin` CLI installs several programs for one row,
/// so there is no single package name to print for it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theNameOf(entry: Entry): string
/// ```
pub(super) fn the_name_of_entry(entry: &Entry) -> String {
    if entry.manager == Manager::Bin {
        return entry.programs.join(", ");
    }
    return entry.package.clone();
}

/// What:
/// The command a person can run to take the install away by hand.
/// Why:
/// An install this tool leaves is a program on `PATH`,
/// so the sentence that leaves it has to say how to remove it;
/// the same words appear in a `list`, in a dry run and in a refusal.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function theCommandOf(entry: Entry): string
/// ```
pub fn the_command_of(entry: &Entry) -> String {
    return match entry.manager {
        Manager::Pnpm => format!("`pnpm remove --global {}`", entry.package),
        Manager::Uv => format!("`uv tool uninstall {}`", entry.package),
        Manager::Rustup => format!("`rustup toolchain uninstall {}`", entry.package),
        Manager::Bin => format!("`bin remove {}`", entry.programs.join(" ")),
    };
}

/// What:
/// The sentence for a recorded install the manager lists at another version than the record's.
/// Why:
/// Something other than this tool reinstalled or upgraded it,
/// so it is that install which is there now and this tool does not take it away;
/// the sentence says what it found and how to remove it if the person wants to.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theChangedSentence(entry: Entry, listed: string): string
/// ```
fn the_changed_sentence(
    entry: &Entry,
    listed: &str,
) -> String {
    return format!(
        "left the {} {} at {listed}: this tool installed {} for the row {} and {} now lists {listed}, so something other than this tool changed it since; {} removes it",
        entry.manager.what(),
        the_name_of_entry(entry),
        entry.version,
        entry.id,
        entry.manager.program(),
        the_command_of(entry)
    );
}

/// What:
/// The sentence for a recorded install the manager no longer lists,
/// which the run only forgets.
/// Why:
/// Someone already removed it with the manager,
/// so the record is what is stale and nothing else has to happen;
/// saying so is what makes the record's own state readable.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theForgottenSentence(entry: Entry): string
/// ```
fn the_forgotten_sentence(entry: &Entry) -> String {
    return format!(
        "forgot the record of the {} {} {} (it was installed for the row {}): {} no longer lists it",
        entry.manager.what(),
        the_name_of_entry(entry),
        entry.version,
        entry.id,
        entry.manager.program()
    );
}

/// What:
/// The sentence for a recorded install that stays because the manager could not be asked.
/// Why:
/// A question that did not answer proves nothing,
/// so nothing is removed and the person is told what to run once the manager answers again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theUnaskedSentence(entry: Entry, why: string): string
/// ```
fn the_unasked_sentence(
    entry: &Entry,
    why: &str,
) -> String {
    return format!(
        "left the {} {} {} alone: {} could not be asked what it lists ({why}); {} removes it once it answers",
        entry.manager.what(),
        the_name_of_entry(entry),
        entry.version,
        entry.manager.program(),
        the_command_of(entry)
    );
}

/// What:
/// The sentence for a recorded install that stays because this run's install of its row failed,
/// or because the entry belongs to another scope.
/// Why:
/// A row whose install failed still needs its install,
/// and an entry a copied record names was never this scope's to remove.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theHeldSentence(entry: Entry, why: string): string
/// ```
fn the_held_sentence(
    entry: &Entry,
    why: &str,
) -> String {
    return format!(
        "left the {} {} {} alone: {why}",
        entry.manager.what(),
        the_name_of_entry(entry),
        entry.version
    );
}

/// What:
/// The plan for one scope:
/// the entries to keep,
/// the entries to remove,
/// and the sentences for what stays.
/// Why:
/// The record and the lock decide most of it,
/// and only the entries the lock no longer asks for cost a manager question,
/// so a scope whose rows all still ask for their installs makes no call at all.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function planTheRetirement(ctx: Context, record: Record, failedIds: string[]): Plan
/// ```
pub fn plan_the_retirement(
    ctx: &Context,
    record: &Record,
    failed_ids: &[String],
) -> Plan {
    let mut plan: Plan = Plan::default();
    // The scope root as the record spells it, which is how an entry of a copied record is told from one of this scope's.
    let own_scope: String = ctx.scope.root.to_string_lossy().to_string();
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
        if asking.is_some() {
            if failed_ids.iter().any(|failed| return failed == id) {
                plan.left.push(the_held_sentence(
                    entry,
                    "this run's install of its row failed, so what is there is not removed this time",
                ));
            }
            plan.kept.insert(id.clone(), entry.clone());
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
            } => plan.left.push(the_unasked_sentence(entry, &why)),
        }
    }
    return plan;
}

/// What:
/// What `list` prints about the record:
/// one line per install the next `install` would remove,
/// asked of the managers exactly as `install` asks,
/// and nothing written.
/// Why:
/// `list` read every tool in sync while a removed row's package was still first on `PATH` (issue 6687),
/// so it now names what the lock no longer asks for and says what would take it away.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function leftovers(ctx: Context): Preview
/// ```
pub fn leftovers(ctx: &Context) -> Preview {
    let file: PathBuf = record_file(ctx);
    let (record, _unreadable): (Record, Option<String>) = read_record(&file);
    let plan: Plan = plan_the_retirement(ctx, &record, &[]);
    let mut preview: Preview = Preview::default();
    for entry in &plan.removals {
        preview.lines.push(format!(
            "the lock no longer asks for this, and `install` removes it: {}",
            the_removal_sentence(entry, false)
        ));
    }
    for sentence in &plan.left {
        preview.lines.push(sentence.clone());
    }
    preview.drifted = !plan.removals.is_empty();
    return preview;
}
