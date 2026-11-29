//! What:
//! What this tool installed for a row through another package manager (`pnpm`,
//! `uv`,
//! `rustup`,
//! the `bin` CLI),
//! and the retirement of that install once the row that asked for it leaves the lock.
//! Why:
//! `install` converges the exposure folder to the lock:
//! a link no row declares is removed.
//! It converged nothing else,
//! so a row taken out of the plan left its pnpm package,
//! its uv tool,
//! its rustup toolchain and its `bin` program installed and ahead of the system's programs on `PATH`,
//! while `list` read every tool in sync (issue 6687).
//! The lock only says what the plan declares now,
//! so the record of what an install put there through a manager is the only memory that can tell
//! a package this tool installed from one a person installed by hand with the same tool.
//! The work is one file per step,
//! named for what it holds:
//! the record (`the_record`),
//! what would leave and what stays,
//! in words (`the_plan`),
//! the removal itself (`the_removal`),
//! and the programs no record names (`what_nothing_records`).
//! A caller imports from this file and never from a part.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // manager-installs.ts
//! export function recordAnInstall(ctx: Context, tool: LockedTool): void
//! export function retireManagerInstalls(ctx: Context, dryRun: boolean, failedIds: string[]): Retirement
//! export function leftovers(ctx: Context): Preview
//! export function leftoversNothingRecords(ctx: Context): string[]
//! ```

/// The record file,
/// and the write a successful install makes to it.
mod the_record;
/// What would leave,
/// what stays and why.
mod the_plan;
/// The installs the known locks still name,
/// read from the locks the version cleanup already reads.
mod what_the_known_locks_name;
/// Whether a rustup channel is a dated nightly,
/// whose retirement belongs to `cargo-shadow lean`.
mod a_dated_nightly_belongs_to_lean;
/// The sentences a retirement says about one install.
mod the_sentences;
/// The removal through the manager that installed it.
mod the_removal;
/// The programs a manager put on the machine that no record names.
mod what_nothing_records;

/// Re-exports the record's entry,
/// the managers it names,
/// the table of their spellings,
/// and the write one install makes.
pub use self::the_record::{
    Entry,
    Manager,
    Record,
    read_record,
    record_an_install,
    record_file,
    write_record,
};
/// Re-exports the table of manager spellings,
/// which a control reads to prove every one reads back.
pub use self::the_record::MANAGER_NAMES;
/// Re-exports the sentences a retirement says about one install.
pub use self::the_sentences::{
    the_command_of,
    the_removal_sentence,
};
/// Re-exports the predicate that leaves a dated nightly's retirement to `cargo-shadow lean`.
pub use self::a_dated_nightly_belongs_to_lean::is_a_dated_nightly;
/// Re-exports what the known locks still name,
/// which is the question the plan asks before any removal.
pub use self::what_the_known_locks_name::{
    NamedInstalls,
    named_installs,
    names_in_lock,
};
/// Re-exports what a `list` prints about the record,
/// which is the same plan without the removal.
pub use self::the_plan::{
    ManagerAnswer,
    Preview,
    ask_the_manager,
    leftovers,
    plan_the_retirement,
};
/// Re-exports the plan the retirement works from,
/// and what the removal did with it.
pub use self::the_removal::{
    Retirement,
    retire_with,
};
/// Re-exports the sentences about programs no record names.
pub use self::what_nothing_records::leftovers_nothing_records;
