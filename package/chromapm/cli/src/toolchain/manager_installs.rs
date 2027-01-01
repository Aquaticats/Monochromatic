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
//! export function retireManagerInstalls(ctx: Context, dryRun: boolean, thisRun: ThisRun | undefined): Retirement
//! export function leftovers(ctx: Context): Preview
//! export function leftoversNothingRecords(ctx: Context): string[]
//! ```

/// What a manager answers when it is asked what it holds.
mod the_manager_answer;
/// What would leave,
/// what stays and why.
mod the_plan;
/// The record files,
/// and the write a successful install makes to one.
mod the_record;
/// The installs the known locks still name,
/// read from the locks the version cleanup already reads.
mod what_the_known_locks_name;

/// Whether a rustup channel is a dated nightly,
/// whose retirement belongs to `cargo-shadow lean`.
mod a_dated_nightly_belongs_to_lean;
/// The removal through the manager that installed it.
mod the_removal;
/// The sentences a retirement says about one install.
mod the_sentences;
/// The one name uv knows a tool by,
/// which every uv comparison here goes through.
mod the_uv_name;
/// The unit tests of uv's name rule.
#[cfg(test)]
mod the_uv_name_tests;
/// What one lock row's own fields name,
/// which is the operating systems,
/// the package or channel,
/// and the programs a row declares.
mod what_a_rows_fields_name;
/// The channel a name `rustup toolchain list` printed stands for,
/// which is how a rustup row is asked whether its toolchain is still there.
mod what_a_rustup_name_names;
/// The unit tests of the channel a listed rustup toolchain's name stands for.
#[cfg(test)]
mod what_a_rustup_name_names_tests;
/// The programs a manager put on the machine that no record names.
mod what_nothing_records;

/// Re-exports the predicate that leaves a dated nightly's retirement to `cargo-shadow lean`.
pub use self::a_dated_nightly_belongs_to_lean::is_a_dated_nightly;
/// Re-exports what a manager answered,
/// and what a `list` prints about the records,
/// which is the same plan without the removal.
pub use self::the_manager_answer::{
    ManagerAnswer,
    ask_the_manager,
};
/// Re-exports the plan,
/// its records,
/// and what `list` prints of it.
pub use self::the_plan::{
    Plan,
    PlannedRemoval,
    Preview,
    RemovalBecause,
    ThisRun,
    leftovers,
    plan_the_retirement,
    plan_the_retirement_with_evidence,
    the_record_in,
    the_removal_of,
};
/// Re-exports the table of manager spellings,
/// which a control reads to prove every one reads back.
pub use self::the_record::MANAGER_NAMES;
/// Re-exports the record's entry,
/// the managers it names,
/// the table of their spellings,
/// and the write one install makes.
pub use self::the_record::{
    Entry,
    HeldRecord,
    Manager,
    Record,
    held_records,
    held_records_and_evidence,
    held_records_for_retirement,
    physical_path,
    read_record,
    record_an_install,
    record_file,
    the_same_install,
    the_unreadable_record_sentence,
    this_scope,
    write_record,
    write_record_at,
};
/// Re-exports the plan the retirement works from,
/// and what the removal did with it.
pub use self::the_removal::{
    Retirement,
    retire_with,
    retire_with_held,
    the_record_after,
};
/// Re-exports the sentences a retirement says about one install,
/// including the one a removal prints when the manager could not be asked.
pub use self::the_sentences::{
    UnansweredRemoval,
    the_command_of,
    the_removal_sentence,
    the_unanswered_removal_sentence,
};
/// Re-exports uv's own name rule,
/// which the listing,
/// the record and the raw lock reader share.
pub use self::the_uv_name::the_uv_name;
/// Re-exports the channel text rustup settles a version on (`1.8` reads `1.8.0`),
/// which the `rustup-components` route compares a listed toolchain with,
/// kept crate-internal because no caller outside needs it.
pub(crate) use self::what_a_rustup_name_names::the_channel_rustup_settles_on;
/// Re-exports the channel a listed rustup toolchain's name stands for,
/// and the rule that matches a default toolchain name with a row's channel.
pub use self::what_a_rustup_name_names::{
    the_channel_a_listed_toolchain_names,
    the_name_matches_the_channel,
};
/// Re-exports the sentences about programs no record names.
pub use self::what_nothing_records::{
    leftovers_nothing_records,
    leftovers_nothing_records_from,
};
/// Re-exports what the known locks still name,
/// which is the question the plan asks before any removal.
pub use self::what_the_known_locks_name::{
    NamedInstalls,
    named_installs,
    names_in_lock,
    the_remedy_for_a_lock_that_cannot_be_read,
    the_remedy_for_a_lock_that_is_not_a_lock,
};
