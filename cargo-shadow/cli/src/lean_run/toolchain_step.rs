//! What:
//! The toolchain step of `cargo-shadow lean run`:
//! the dated nightlies nothing holds,
//! and the `rustup` call that removes one.
//! Why:
//! It is a mechanism of its own,
//! and it sits in a file of its own because `src/lean_run_steps.rs` has no code line left (`rust/max-lines`,
//! 300).
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! export function runToolchains(toolchains: string, pinned: Pins, dryRun: boolean, deadline: Deadline, env: GuardEnvironment): string[]
//! ```

/// What:
/// `use crate::bounded_run::{Bound, RunError, output_within};` imports the bounded call every program of a pass goes through.
/// Why:
/// `rustup toolchain uninstall` is bounded like every other program a pass starts.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Bound, RunError, outputWithin } from '../bounded_run.ts'
/// ```
use crate::bounded_run::{
    Bound,
    RunError,
    output_within,
};
/// What:
/// `use crate::lean_guard::GuardEnvironment;` imports the process table a toolchain's use is read against.
/// Why:
/// A nightly a process runs a program from is kept.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { GuardEnvironment } from '../lean_guard.ts'
/// ```
use crate::lean_guard::GuardEnvironment;
/// What:
/// `use crate::lean_identity::Deadline;` imports the run's deadline,
/// which the uninstall is bounded by.
/// Why:
/// The grace period is weighed against the pass's own clock instead,
/// and that clock is read where the retirement is decided.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import type { Deadline } from '../lean_identity.ts'
/// ```
use crate::lean_identity::Deadline;
/// What:
/// `use crate::lean_policy::GRACE_SECONDS;` imports the grace period a toolchain is kept for.
/// Why:
/// A nightlies installed within the grace period is kept whatever pins it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { GRACE_SECONDS } from '../lean_policy.ts'
/// ```
use crate::lean_policy::GRACE_SECONDS;
/// What:
///     `UnreadTable` says the process table was not read whole,
///     and `unread_table_line` is the line a step prints for what it then kept.
/// Why:
///     The toolchain step prints it once for all the nightlies it kept for this.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { type UnreadTable, unreadTableLine } from '../lean-proc-scan.ts'
/// ```
use crate::lean_proc_scan::{
    UnreadTable,
    unread_table_line,
};
/// What:
/// `use crate::lean_run_report::gib;` imports the figure the summary line shows.
/// Why:
/// The toolchain line counts what it retired in gibibytes,
/// as every other mechanism's line does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { gib } from '../lean_run_report.ts'
/// ```
use crate::lean_run_report::gib;
/// What:
/// `use crate::lean_rustup_toolchains::{...};` imports the retirement and the pin set it reads.
/// Why:
/// This step is the caller of `retire_nightlies`.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { Pins, ToolchainVerdict, Uninstaller, installedToolchains, retireNightlies } from '../lean_rustup_toolchains.ts'
/// ```
use crate::lean_rustup_toolchains::{
    Pins,
    ToolchainVerdict,
    Uninstaller,
    installed_toolchains,
    retire_nightlies,
};
/// What:
/// `use std::path::Path;` imports the borrowed path type the toolchains directory is named by.
/// Why:
/// The step is given the directory rustup keeps its toolchains in.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// type Path = string
/// ```
use std::path::Path;
/// What:
/// `use std::process::Command;` imports the program a `rustup` call starts.
/// Why:
/// The uninstall is `rustup`'s own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { spawnSync } from 'node:child_process'
/// ```
use std::process::Command;
/// What:
/// `use std::time::Duration;` imports the bound of one `rustup` call.
/// Why:
/// Nothing waits without end.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNINSTALL_LIMIT = 600_000
/// ```
use std::time::Duration;
/// What:
/// `` const UNINSTALL_LIMIT: Duration``  is how long `rustup toolchain uninstall` may take.
/// Why:
/// It is the same bound every other program of a pass has (`lean_run_steps::UNINSTALL_LIMIT`),
/// and one copy of the number is kept here.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const UNINSTALL_LIMIT = 600_000
/// ```
const UNINSTALL_LIMIT: Duration = Duration::from_secs(600);

/// What:
/// `struct RealRustup` is the uninstaller a real run uses:
/// `rustup toolchain uninstall <name>` under a bound.
/// Why:
/// The removal of a toolchain is rustup's own,
/// so this tool never deletes a toolchain directory itself.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// class RealRustup { uninstall(name: string): void { spawnSync('rustup', ['toolchain', 'uninstall', name]) } }
/// ```
struct RealRustup;

/// Uninstalls a toolchain through `rustup`.
impl Uninstaller for RealRustup {
    /// Runs `rustup toolchain uninstall` with a deadline.
    fn uninstall(
        &self,
        directory_name: &str,
    ) -> Result<(), String> {
        let bound: Bound = Bound {
            limit: UNINSTALL_LIMIT,
            what: format!("rustup toolchain uninstall {directory_name}"),
            rerun: String::from("cargo-shadow lean run"),
        };
        return match output_within(
            Command::new("rustup").args(["toolchain", "uninstall", directory_name]),
            None,
            &bound,
        ) {
            Ok(output) if output.status.success() => Ok(()),
            Ok(output) => Err(String::from_utf8_lossy(&output.stderr).trim().to_string()),
            Err(RunError::TimedOut {
                what,
                limit,
                ..
            }) => Err(format!(
                "{what} did not finish within {} s",
                limit.as_secs()
            )),
            Err(other) => Err(other.to_string()),
        };
    }
}

/// What:
/// `pub fn run_toolchains(toolchains: &Path, pinned: &Pins, dry_run: bool, deadline: &Deadline, environment: &GuardEnvironment) -> Vec<String>`
/// retires the dated nightlies nothing holds.
/// Why:
/// The owner's answer "Rust toolchains (Recommended)".
/// A pin file the pass could not read keeps every dated nightly,
/// and one line of the answer names it.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// export function runToolchains(toolchains: string, pinned: Pins, dryRun: boolean, deadline: Deadline, env: GuardEnvironment): string[]
/// ```
pub fn run_toolchains(
    toolchains: &Path,
    pinned: &Pins,
    dry_run: bool,
    deadline: &Deadline,
    environment: &GuardEnvironment,
) -> Vec<String> {
    let installed = installed_toolchains(toolchains);
    let mut log: Vec<String> = Vec::new();
    // What: `crate::lean_clock::pass_now()` is the clock this pass weighs every age against: the wall clock less any step it was set
    // forward by, which every other mechanism of this run also reads.
    // Why: the grace period is an age, so a nightly changed inside it must not go because a clock was stepped: read against the raw
    // wall clock, a step of more than seven days less the nightly's own age retired a toolchain nothing had stopped using
    // (High 1 of the second-pass read of `0.1.5-alpha.29`).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const now = leanClock.passNow();
    // ```
    let now: i64 = crate::lean_clock::pass_now();
    let verdicts = retire_nightlies(
        &installed,
        pinned,
        &environment.proc_root,
        environment.own_pid,
        GRACE_SECONDS,
        now,
        dry_run,
        &RealRustup,
        deadline,
        &mut log,
    );
    let verb: &str = if dry_run { "would retire" } else { "retired" };
    let mut lines: Vec<String> = Vec::new();
    let mut retired: usize = 0;
    let mut bytes: u64 = 0;
    // One refusal for each nightly kept because the process table was not read.
    let mut unread: Vec<UnreadTable> = Vec::new();
    for (name, verdict) in &verdicts {
        match verdict {
            ToolchainVerdict::Retired {
                bytes: freed,
            } => {
                retired += 1;
                bytes += freed;
            }
            ToolchainVerdict::Keep(why) => lines.push(format!("  kept {name}: {why}")),
            // `clone` copies the refusal out of the borrowed verdict.
            ToolchainVerdict::KeptTableUnread(why) => unread.push(why.clone()),
            ToolchainVerdict::Skip(why) => lines.push(format!("  skipped {name}: {why}")),
        }
    }
    lines.insert(
        0,
        format!(
            "toolchains: {} dated nightlies judged; {verb} {retired} ({}){frozen}",
            verdicts.len(),
            gib(bytes),
            frozen = match pinned.files_not_read_count() {
                0 => String::new(),
                count => format!(
                    "; retirement frozen by {count} pin file(s) or ledger(s) this pass could not read"
                ),
            }
        ),
    );
    // What: one line says that a pin file could not be read, and what that did to the pass.
    // Why: every dated nightly is kept for that reason, and a reader of the counts must see why none was judged unpinned
    // (High 1 of the alpha.22 read).
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // if (pinned.unreadReason() !== undefined) lines.push(`  no dated nightly is retired: ${pinned.unreadReason()}`);
    // ```
    if let Some(why) = pinned.unread_reason() {
        lines.push(format!("  no dated nightly is retired: {why}"));
    }
    lines.extend(unread_table_line(&unread, "dated nightl(ies) stay"));
    return lines;
}
