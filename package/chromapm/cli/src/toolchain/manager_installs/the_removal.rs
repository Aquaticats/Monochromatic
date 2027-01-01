//! What:
//! The removal itself:
//! the manager's own command that takes one install away,
//! the read-back that proves it went,
//! and the records the run writes afterwards.
//! Why:
//! `install` converges the exposure folder to the lock by removing what no row declares,
//! and this is the same step for what a manager installed for such a row:
//! a real run removes and then writes the records of what is still there,
//! a dry run prints the same lines and writes nothing,
//! and a removal the manager refused is a failure that keeps the entry,
//! so the next run tries again.
//! What a manager installed is one install for the whole account,
//! so the entry may live in another checkout's record and the write-back goes to that file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-removal.ts
//! export type Retirement = { removed: string[]; left: string[]; forgotten: string[]; failed: [string, string][] };
//! export function retireWith(ctx: Context, dryRun: boolean, thisRun: ThisRun | undefined, extraLocks: string[]): Retirement;
//! ```

/// Imports the path type the records and a named `--lockfile` file are held in.
use std::path::{
    Path,
    PathBuf,
};

/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;
/// Imports `RunRequest` from `super::super::runner`.
use super::super::runner::RunRequest;
/// Imports `ScopeKind` from `super::super::scope`,
/// the scope a control reads a record back in and a remedy names.
use super::super::scope::ScopeKind;
/// Imports the builder of the command a remedy prints.
use super::super::the_command_a_remedy_prints::the_command;
/// Imports that this run read the machine-wide lock,
/// which is what a later run's absence is judged against.
use super::super::worktrees::record_that_this_run_read_the_machine_wide_lock;

/// Imports the plan and the answer the manager gave.
use super::the_manager_answer::{
    ManagerAnswer,
    ask_the_manager,
};
/// Imports the plan the removal works from.
use super::the_plan::{
    PlannedRemoval,
    ThisRun,
    plan_the_retirement_with_evidence,
    reason_to_keep_before_removal,
    the_removal_of,
};
/// Imports what this module uses from `super::the_record`.
use super::the_record::{
    Entry,
    HeldRecord,
    Manager,
    Record,
    held_records,
    the_same_install,
    write_record_at,
};
/// Imports the sentence that names what an entry holds.
use super::the_sentences::{
    UnansweredRemoval,
    the_name_of_entry,
    the_unanswered_removal_sentence,
};

/// What:
/// What a retirement run did:
/// the installs it removed,
/// the ones it left with the reason,
/// the records it only forgot,
/// and the removals the manager refused.
/// Why:
/// `install` prints these beside its other convergence lines,
/// and every removal a manager refused has to end the command non-zero with the manager's own words,
/// which is the failure list.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Retirement = { removed: string[]; left: string[]; forgotten: string[]; failed: [string, string][] };
/// ```
#[derive(Clone, Debug, Default, Eq, PartialEq)]
pub struct Retirement {
    /// What the run could not read and what that answer keeps,
    /// one line each,
    /// printed before any line about a removal.
    pub notices: Vec<String>,
    /// One sentence per install this run removed.
    pub removed: Vec<String>,
    /// One sentence per install it left,
    /// saying what it is and why.
    pub left: Vec<String>,
    /// One sentence per record it forgot,
    /// because the manager no longer lists what the record names.
    pub forgotten: Vec<String>,
    /// Tool id and the manager's own words for a removal that failed.
    pub failed: Vec<(String, String)>,
}

/// What:
/// The request that takes one recorded install away,
/// with the program and its arguments as a person would type them.
/// Why:
/// Each manager has one command for the install it made,
/// and the `bin` CLI takes each program by the path of the file it installed,
/// which is the only spelling its own name resolution accepts
/// (see `the_bin_removal`).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRemovalRequest(ctx: Context, entry: Entry): RunRequest
/// ```
fn the_removal_request(
    ctx: &Context,
    entry: &Entry,
) -> Result<RunRequest, ToolchainError> {
    // What:
    // the manager's program, or the failure of a `rustup` question this command ended at its deadline.
    // Why:
    // Without a program there is no request to make,
    // and a removal that ran from a program nobody named would take away something this run did not choose;
    // the failure leaves the recorded install in place.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const program = theManagerProgram(ctx, entry.manager);  // throws the deadline failure
    // ```
    let program: String = super::the_manager_answer::the_manager_program_of(ctx, entry.manager)?;
    // What:
    // the request each manager's own removal command makes, wrapped as the success of building one.
    // Why:
    // The caller runs it and reports what the manager answered.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return manager === 'pnpm' ? thePnpmRemoval(ctx, program, entry) : ...;
    // ```
    return Ok(match entry.manager {
        Manager::Pnpm => the_pnpm_removal(ctx, &program, entry),
        Manager::Uv => ctx.request(&program, &["tool", "uninstall", &entry.package]),
        Manager::Rustup => ctx.request(&program, &["toolchain", "uninstall", &entry.package]),
        Manager::Bin => the_bin_removal(ctx, &program, entry),
    });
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
fn the_pnpm_removal(
    ctx: &Context,
    program: &str,
    entry: &Entry,
) -> RunRequest {
    return ctx.pnpm_request(program, &["remove", "--global", &entry.package]);
}

/// What:
/// `bin remove <path>...` for every program the row declared,
/// with each path spelled in full inside the toolchain's bin folder,
/// run with the configuration file this scope seeded.
/// Why:
/// The `bin` CLI resolves its argument with `exec.LookPath` and then requires the answer to be the path its own
/// configuration holds (`getBinPath`,
/// `cmd/root.go:134-157` of `v0.30.0`).
/// The child's `PATH` starts with the exposure folder,
/// where an installed program is still linked while the retirement runs,
/// so a bare name resolves to that link and `bin remove` refuses it with
/// `binary path <exposure>/<name> not found` (`cmd/remove.go`).
/// A name with a slash is looked up as a path and is the configuration's own spelling,
/// so one call takes every program the row declared and one run is enough.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theBinRemoval(ctx: Context, program: string, entry: Entry): RunRequest
/// ```
fn the_bin_removal(
    ctx: &Context,
    program: &str,
    entry: &Entry,
) -> RunRequest {
    let mut args: Vec<String> = vec!["remove".to_string()];
    for name in &entry.programs {
        args.push(
            ctx.scope
                .toolchain_bin_dir
                .join(name)
                .to_string_lossy()
                .to_string(),
        );
    }
    let mut request: RunRequest = ctx.request(
        program,
        &args.iter().map(String::as_str).collect::<Vec<&str>>(),
    );
    let mut env = ctx.path_env();
    env.insert(
        "BIN_CONFIG".to_string(),
        ctx.scope.bin_config_file.to_string_lossy().to_string(),
    );
    request.env = Some(env);
    return request;
}

/// What:
/// Runs the plan's removals and answers with what happened.
/// Why:
/// A real run removes what the plan names and writes the records that remain;
/// a dry run prints the lines of that same plan and touches neither the manager nor a record;
/// and a removal whose manager refused keeps its entry so the next run asks again.
/// A record that cannot be written after its removal happened is a failure of its own,
/// named beside the removals rather than in place of them:
/// the package is gone,
/// and the sentence that says so is what a person needs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function retireWith(ctx: Context, dryRun: boolean, thisRun: ThisRun | undefined, extraLocks: string[]): Retirement  // throws
/// ```
pub fn retire_with(
    ctx: &Context,
    dry_run: bool,
    this_run: Option<ThisRun<'_>>,
    extra_locks: &[PathBuf],
) -> Result<Retirement, ToolchainError> {
    let held: Vec<HeldRecord> = held_records(ctx)?;
    return retire_with_held(ctx, held, None, dry_run, this_run, extra_locks);
}

/// What:
/// Runs the plan for records this run already read,
/// and with the folder record evidence it already read when it has it.
/// Why:
/// A full install reads the records once and both scans use them.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function retireWithHeld(ctx, held, evidence, dryRun, thisRun, extraLocks): Retirement  // throws
/// ```
pub fn retire_with_held(
    ctx: &Context,
    held: Vec<HeldRecord>,
    evidence: Option<&super::super::installed_folders::FolderEvidence>,
    dry_run: bool,
    this_run: Option<ThisRun<'_>>,
    extra_locks: &[PathBuf],
) -> Result<Retirement, ToolchainError> {
    let plan = plan_the_retirement_with_evidence(ctx, &held, this_run, extra_locks, evidence)?;
    // What: the lines this run adds about what it could not record, then the plan's own lines for what stays.
    // Why: the record of locks read or written is what a later run reads a machine-wide lock's absence against, so a
    //  run that
    //  read that lock writes it down, and a run that could not says so where a person is already reading about this
    //  run's decisions (F1 of the second-pass read of `0.2.7-alpha.29`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const recorded = recordThatThisRunReadTheMachineWideLock(ctx.scope, !dryRun);
    // const left = recorded ? [recorded, ...plan.left] : plan.left;
    // ```
    let mut left: Vec<String> = Vec::new();
    if let Some(line) = record_that_this_run_read_the_machine_wide_lock(
        ctx.scope,
        !dry_run,
        &the_command(ctx.scope.kind, "prune", ""),
    ) {
        left.push(line);
    }
    left.extend(plan.left);
    let mut outcome: Retirement = Retirement {
        notices: plan.notices,
        left,
        forgotten: plan.forgotten,
        ..Retirement::default()
    };
    let mut after: Vec<HeldRecord> = plan.held;
    for one in &plan.removals {
        if dry_run {
            outcome.removed.push(the_removal_of(one, false));
            continue;
        }
        // A fresh claim keeps the package and the record that identifies its owner.
        // An explicit lock that breaks during the run still fails the command.
        let removal = match reason_to_keep_before_removal(ctx, &one.entry, extra_locks) {
            Ok(Some(reason)) => {
                outcome.left.push(reason);
                put_it_back(&mut after, &held, one);
                continue;
            }
            Ok(None) => remove_one(ctx, &one.entry),
            Err(error) => Err(error),
        };
        match removal {
            Ok(()) => outcome.removed.push(the_removal_of(one, true)),
            Err(error) => {
                // The manager refused, or its own listing still names the install afterwards: the record keeps
                // the entry, so the next run asks the same question again.
                outcome.failed.push((one.entry.id.clone(), error.text()));
                put_it_back(&mut after, &held, one);
            }
        }
    }
    if !dry_run && let Err(error) = write_the_changed_records(&held, &after) {
        outcome
            .failed
            .push(("manager installs record".to_string(), error.text()));
    }
    return Ok(outcome);
}

/// What:
/// Puts the entry of a removal that failed back into the record it came from,
/// in the list it was read from.
/// Why:
/// A refused removal must leave the record as it was,
/// and a superseded entry is not the install the row asks for now,
/// so it goes back under `superseded` rather than among the current installs.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function putItBack(after: HeldRecord[], held: HeldRecord[], removal: PlannedRemoval): void
/// ```
fn put_it_back(
    after: &mut [HeldRecord],
    held: &[HeldRecord],
    removal: &PlannedRemoval,
) {
    let was_superseded: bool = held
        .iter()
        .find(|one| return one.file == removal.file)
        .is_some_and(|one| {
            return !one
                .record
                .installs
                .get(&removal.entry.id)
                .is_some_and(|current| return the_same_install(current, &removal.entry));
        });
    for one in after.iter_mut() {
        if one.file != removal.file {
            continue;
        }
        if was_superseded {
            if !one.record.superseded.contains(&removal.entry) {
                one.record.superseded.push(removal.entry.clone());
            }
        } else {
            one.record
                .installs
                .insert(removal.entry.id.clone(), removal.entry.clone());
        }
        return;
    }
}

/// What:
/// Writes every record whose content this run changed,
/// and leaves the others untouched.
/// Why:
/// A record this run read but did not judge should stay exactly as it is,
/// and a write a second run does not need is a chance to lose that run's entry.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function writeTheChangedRecords(before: HeldRecord[], after: HeldRecord[]): void  // throws
/// ```
fn write_the_changed_records(
    before: &[HeldRecord],
    after: &[HeldRecord],
) -> Result<(), ToolchainError> {
    for one in after {
        let unchanged: bool = before
            .iter()
            .find(|was| return was.file == one.file)
            .is_some_and(|was| return was.record == one.record);
        if unchanged {
            continue;
        }
        write_record_at(&one.file, &one.record)?;
    }
    return Ok(());
}

/// What:
/// Runs one entry's removal request and proves it went by asking the manager again.
/// Why:
/// A manager that exits 0 has still not said the install is gone,
/// and this tool never reports a removal it did not see:
/// the same read-back the install made is the one that decides here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function removeOne(ctx: Context, entry: Entry): void  // throws
/// ```
fn remove_one(
    ctx: &Context,
    entry: &Entry,
) -> Result<(), ToolchainError> {
    // What:
    // the manager's own removal command,
    // or the reason there is none to run, which leaves the install where it is.
    // Why:
    // The caller must not report a removal it did not make;
    // the failure is returned as this run's failure for that install.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const request = theRemovalRequest(ctx, entry);  // throws the deadline failure
    // ```
    let request: RunRequest = the_removal_request(ctx, entry)?;
    let command: String = the_command_text(&request);
    let outcome = ctx.run(&request);
    if !outcome.succeeded() {
        return Err(ToolchainError::failure(format!(
            "`{command}` could not remove the {} {} (installed for the row {}): it exited with status {}: {}; \
             fix what {} reports and run the command again",
            entry.manager.what(),
            the_name_of_entry(entry),
            entry.id,
            outcome.code,
            outcome.stderr.trim(),
            entry.manager.program()
        )));
    }
    return match ask_the_manager(ctx, entry) {
        ManagerAnswer::Absent => Ok(()),
        ManagerAnswer::Listed {
            version,
        } => Err(ToolchainError::failure(format!(
            "`{command}` exited 0 for the {} {} (installed for the row {}), but {} still lists it at {version}; \
             check that {} can remove it, then run the command again",
            entry.manager.what(),
            the_name_of_entry(entry),
            entry.id,
            entry.manager.program(),
            entry.manager.program()
        ))),
        ManagerAnswer::CannotAsk {
            why,
        } => Err(ToolchainError::failure(the_unanswered_removal_sentence(
            ctx.scope.kind,
            UnansweredRemoval {
                command: &command,
                what: entry.manager.what(),
                name: &the_name_of_entry(entry),
                id: &entry.id,
                program: entry.manager.program(),
                why: &why,
            },
        ))),
    };
}

/// What:
/// A request as the sentence about it spells it:
/// the program and its arguments.
/// Why:
/// A person reads what was run,
/// and the command is the one they can repeat by hand.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theCommandText(request: RunRequest): string
/// ```
fn the_command_text(request: &RunRequest) -> String {
    if request.args.is_empty() {
        return request.command.clone();
    }
    return format!("{} {}", request.command, request.args.join(" "));
}

/// What:
/// The record of one file,
/// as a control reads it back.
/// Why:
/// A controlled removal has to show what the file holds afterwards,
/// not only what the run printed.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRecordAfter(file: string): Record
/// ```
pub fn the_record_after(
    scope: ScopeKind,
    file: &Path,
) -> Record {
    return super::the_plan::the_record_in(scope, file);
}
