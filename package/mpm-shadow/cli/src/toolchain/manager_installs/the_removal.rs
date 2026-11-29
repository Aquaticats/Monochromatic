//! What:
//! The removal itself:
//! the manager's own command that takes one install away,
//! the read-back that proves it went,
//! and the record the run writes afterwards.
//! Why:
//! `install` converges the exposure folder to the lock by removing what no row declares,
//! and this is the same step for what a manager installed for such a row:
//! a real run removes and then writes the record of what is still there,
//! a dry run prints the same lines and writes nothing,
//! and a removal the manager refused is a failure that keeps the entry,
//! so the next run tries again.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // the-removal.ts
//! export type Retirement = { removed: string[]; left: string[]; forgotten: string[]; failed: [string, string][] };
//! export function retireWith(ctx: Context, dryRun: boolean, failedIds: string[], extraLocks: string[]): Retirement;
//! ```

/// Imports the directory type a named `--lock` file is held in.
use std::path::PathBuf;

/// Imports `RunRequest` from `super::super::runner`.
use super::super::runner::RunRequest;
/// Imports `Context` from `super::super::context`.
use super::super::context::Context;
/// Imports `ToolchainError` from `super::super::error`.
use super::super::error::ToolchainError;

/// Imports what this module uses from `super::the_record`.
use super::the_record::{
    Entry,
    Manager,
    Record,
    read_record,
    record_file,
    write_record,
};
/// Imports the plan and the answer the manager gave.
use super::the_plan::{
    ManagerAnswer,
    ask_the_manager,
    plan_the_retirement,
};
/// Imports the sentences a retirement says.
use super::the_sentences::{
    the_name_of_entry,
    the_removal_sentence,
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
/// The requests that take one recorded install away,
/// in the order they run.
/// Why:
/// Each manager has one command for it,
/// and the `bin` CLI takes one program at a time,
/// so a bin-sourced row is several requests.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function theRemovalRequests(ctx: Context, entry: Entry): RunRequest[]
/// ```
fn the_removal_requests(
    ctx: &Context,
    entry: &Entry,
) -> Vec<RunRequest> {
    let program: String = super::the_plan::the_manager_program_of(ctx, entry.manager);
    let mut requests: Vec<RunRequest> = Vec::new();
    match entry.manager {
        Manager::Pnpm => requests.push(super::the_plan::the_pnpm_removal(ctx, &program, entry)),
        Manager::Uv => requests.push(ctx.request(
            &program,
            &["tool", "uninstall", &entry.package],
        )),
        Manager::Rustup => requests.push(ctx.request(
            &program,
            &["toolchain", "uninstall", &entry.package],
        )),
        Manager::Bin => {
            // What: one `bin remove <name>` per program the row declared,
            //  each run with the configuration file this scope seeded.
            // Why: the `bin` CLI removes one program at a time,
            //  and its configuration is what tells it which folder those programs are in.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // for (const name of entry.programs) requests.push(binRequest(program, ['remove', name], ctx));
            // ```
            for name in &entry.programs {
                let mut request: RunRequest = ctx.request(&program, &["remove", name]);
                let mut env = ctx.path_env();
                env.insert(
                    "BIN_CONFIG".to_string(),
                    ctx.scope.bin_config_file.to_string_lossy().to_string(),
                );
                request.env = Some(env);
                requests.push(request);
            }
        }
    }
    return requests;
}

/// What:
/// Runs the plan's removals and answers with what happened.
/// Why:
/// A real run removes what the plan names and writes the record that remains;
/// a dry run prints the lines of that same plan and touches neither the manager nor the record;
/// and a removal whose manager refused keeps its entry so the next run asks again.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function retireWith(ctx: Context, dryRun: boolean, failedIds: string[], extraLocks: string[]): Retirement  // throws
/// ```
pub fn retire_with(
    ctx: &Context,
    dry_run: bool,
    failed_ids: &[String],
    extra_locks: &[PathBuf],
) -> Result<Retirement, ToolchainError> {
    let file = record_file(ctx);
    let (record, unreadable): (Record, Option<String>) = read_record(&file);
    if let Some(warning) = unreadable {
        return Err(ToolchainError::failure(warning));
    }
    let plan = plan_the_retirement(ctx, &record, failed_ids, extra_locks)?;
    let mut outcome: Retirement = Retirement {
        left: plan.left,
        forgotten: plan.forgotten,
        ..Retirement::default()
    };
    let mut remaining: Record = plan.kept;
    for entry in &plan.removals {
        if dry_run {
            outcome.removed.push(the_removal_sentence(entry, false));
            remaining.insert(entry.id.clone(), entry.clone());
            continue;
        }
        match remove_one(ctx, entry) {
            Ok(()) => outcome.removed.push(the_removal_sentence(entry, true)),
            Err(error) => {
                // The manager refused, or its own listing still names the install afterwards: the record keeps
                // the entry, so the next run asks the same question again.
                outcome
                    .failed
                    .push((entry.id.clone(), error.message.clone()));
                remaining.insert(entry.id.clone(), entry.clone());
            }
        }
    }
    if !dry_run {
        write_record(ctx, &remaining)?;
    }
    return Ok(outcome);
}

/// What:
/// Runs one entry's removal requests and proves it went by asking the manager again.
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
    let requests: Vec<RunRequest> = the_removal_requests(ctx, entry);
    // What: the first request as a person would type it, which the failure sentences name.
    // Why: a person reads the command that failed, and repeating it by hand is the remedy the sentence offers.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const first = requests.length > 0 ? commandText(requests[0]) : manager.program();
    // ```
    let first: String = match requests.first() {
        Some(request) => the_command_text(request),
        None => entry.manager.program().to_string(),
    };
    for request in &requests {
        let outcome = ctx.run(request);
        if !outcome.succeeded() {
            return Err(ToolchainError::failure(format!(
                "`{}` could not remove the {} {} (installed for the row {}): it exited with status {}: {}; \
                 fix what {} reports and run the command again",
                first,
                entry.manager.what(),
                the_name_of_entry(entry),
                entry.id,
                outcome.code,
                outcome.stderr.trim(),
                entry.manager.program()
            )));
        }
    }
    return match ask_the_manager(ctx, entry) {
        ManagerAnswer::Absent => Ok(()),
        ManagerAnswer::Listed {
            version,
        } => Err(ToolchainError::failure(format!(
            "`{first}` exited 0 for the {} {} (installed for the row {}), but {} still lists it at {version}; \
             check that {} can remove it, then run the command again",
            entry.manager.what(),
            the_name_of_entry(entry),
            entry.id,
            entry.manager.program(),
            entry.manager.program()
        ))),
        ManagerAnswer::CannotAsk {
            why,
        } => Err(ToolchainError::failure(format!(
            "`{first}` ran for the {} {} (installed for the row {}), but {} could not be asked afterwards \
             whether it went ({why}); run `mpm-shadow list` once {} answers",
            entry.manager.what(),
            the_name_of_entry(entry),
            entry.id,
            entry.manager.program(),
            entry.manager.program()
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
