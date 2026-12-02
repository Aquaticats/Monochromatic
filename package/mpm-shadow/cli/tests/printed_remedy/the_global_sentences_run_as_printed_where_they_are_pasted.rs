//! What:
//! The control that runs a machine-wide sentence exactly as printed,
//! in a fresh shell whose `PATH` holds only that scope's own directories,
//! for the three states the sentences are printed from that a disposable home can build offline:
//! a plan with no lock,
//! a plan ahead of its lock in a way offline `install --lockfile-only` repairs,
//! and a frozen `install` that found no lock at all.
//! Why:
//! The sentence is the whole remedy a person is given,
//! and a machine-wide run that named a verb with no `-g` was a second refusal when it was pasted:
//! measured on 2026-11-11 in a home laid out like this machine's,
//! `mpm-shadow install --global --lockfile-only --offline` printed
//! `run \`mpm-shadow update\` to resolve the plan's tools and write it`,
//! and that command, run as printed, exited 2 with
//! `no toolchain.plan.jsonc in <dir> or any parent directory;
//! run mpm-shadow inside the repository,
//! set MONOCHROMATIC_WORKTREE_ROOT,
//! or use --global`
//! (issue 6402).
//! The machine is `a_machine_with_both_scopes_installed`'s,
//! so nothing here reads or writes the real `~/.config`, `~/.local` or `~/.cargo`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // printed_remedy/the_global_sentences_run_as_printed_where_they_are_pasted.test.ts
//! const printed = refusalOf(install('--global', '--lockfile-only', '--offline'));
//! const command = printedCommand(printed);
//! expect(shell(command, Place.Global).status).toBe(0);
//! ```

use std::fs;
use std::path::PathBuf;

use mpm_shadow::toolchain::lock::parse_lock;
use mpm_shadow::toolchain::scope::ScopeKind;

use crate::a_machine_with_both_scopes_installed::{
    Machine,
    Place,
};
use crate::text;

/// The machine-global plan that declares no tool,
/// so a run that resolves it needs no network and writes an empty lock.
const AN_EMPTY_PLAN: &str = "{\n  \"schemaVersion\": 1,\n  \"tools\": {}\n}\n";

/// What:
/// The command a refusal prints that starts with the program,
/// which is the whole remedy a person pastes.
/// Why:
/// A sentence prints other backticked words before its command
/// (`--frozen-lockfile`,
/// a lock file),
/// so the program is what identifies the command,
/// and a sentence whose command named another program fails here.
fn a_refusal_holding_a_command(stderr: &str) -> String {
    let mut rest: &str = stderr;
    while let Some(open) = rest.find('`') {
        let after: &str = &rest[open + 1..];
        let Some(close) = after.find('`') else {
            break;
        };
        let span: &str = &after[..close];
        if span.starts_with("mpm-shadow ") {
            return span.to_string();
        }
        rest = &after[close + 1..];
    }
    panic!("the refusal prints no command starting with the program: {stderr}");
}

#[test]
fn a_plan_with_no_lock_prints_a_command_that_writes_the_lock_where_it_is_pasted() {
    let machine = Machine::new();
    let installed = machine.install_global();
    assert_eq!(
        installed.status.code(),
        Some(0),
        "the machine-global install failed:\n{}",
        text(&installed.stderr)
    );
    // What: the state the sentence is about: a machine-wide plan and no machine-wide lock.
    // Why: `install --lockfile-only --offline` reads the lock before it writes one,
    //  and its refusal is the sentence issue 6402 quoted.
    fs::remove_file(machine.global_lock_file()).expect("remove the global lock");
    machine.write_global_plan_text(AN_EMPTY_PLAN);

    let refused = machine.shell(
        "mpm-shadow install --global --lockfile-only --offline",
        Place::Global,
    );
    assert_ne!(refused.status.code(), Some(0), "no lock is a refusal");
    let printed: String = text(&refused.stderr);
    let remedy: String = a_refusal_holding_a_command(&printed);
    assert!(
        remedy.contains("-g"),
        "the machine-wide sentence names its scope word: {printed}"
    );

    let ran = machine.shell(&remedy, Place::Global);
    assert_eq!(
        ran.status.code(),
        Some(0),
        "`{remedy}` must run as printed in a fresh shell; it printed\n{}\n{}",
        text(&ran.stdout),
        text(&ran.stderr)
    );
    let lock: String =
        fs::read_to_string(machine.global_lock_file()).expect("the remedy wrote the global lock");
    let parsed =
        parse_lock(ScopeKind::Global, &lock, "the lock the remedy wrote").expect("the lock parses");
    assert!(
        parsed.lock.tools.is_empty(),
        "the plan declares no tool, so the lock it wrote names none: {lock}"
    );
}

#[test]
fn a_plan_ahead_of_its_lock_prints_a_command_that_writes_the_lock_where_it_is_pasted() {
    let machine = Machine::new();
    let installed = machine.install_global();
    assert_eq!(
        installed.status.code(),
        Some(0),
        "the machine-global install failed:\n{}",
        text(&installed.stderr)
    );
    // What: a plan ahead of its lock in a way offline `install --lockfile-only` repairs:
    //  the row declares no bin, and the lock still holds the one the fixture installed.
    // Why: that is the arm of the refusal whose remedy is `install --lockfile-only --offline`,
    //  which needs no network and so runs as printed in this fixture.
    machine.write_a_global_plan_with_bins(&[]);

    // What: `list` is the command that refuses a lock which disagrees with its plan;
    //  a non-frozen `install` writes these edits itself instead.
    // Why: the sentence this control runs is the one that refusal prints.
    let refused = machine.shell("mpm-shadow list --global", Place::Global);
    assert_ne!(
        refused.status.code(),
        Some(0),
        "a disagreement is a refusal"
    );
    let printed: String = format!("{}{}", text(&refused.stdout), text(&refused.stderr));
    assert!(
        printed.contains("plan and lock disagree"),
        "the disagreement is what refused: {printed}"
    );
    let remedy: String = a_refusal_holding_a_command(&printed);
    assert!(
        remedy.contains("-g") && remedy.contains("--lockfile-only"),
        "the machine-wide sentence names the machine's lockfile-only run: {printed}"
    );

    let ran = machine.shell(&remedy, Place::Global);
    assert_eq!(
        ran.status.code(),
        Some(0),
        "`{remedy}` must run as printed in a fresh shell; it printed\n{}\n{}",
        text(&ran.stdout),
        text(&ran.stderr)
    );
    let lock: String =
        fs::read_to_string(machine.global_lock_file()).expect("read the global lock");
    let parsed =
        parse_lock(ScopeKind::Global, &lock, "the lock the remedy wrote").expect("the lock parses");
    assert!(
        parsed.lock.tools[0].declaration.bins.is_empty(),
        "the lock took the plan's row, which declares no bin: {lock}"
    );
    let after = machine.shell("mpm-shadow list --global", Place::Global);
    assert!(
        !format!("{}{}", text(&after.stdout), text(&after.stderr))
            .contains("plan and lock disagree"),
        "`{remedy}` left the machine's plan and lock agreeing"
    );
}

#[test]
fn a_frozen_install_with_no_lock_prints_a_command_that_writes_the_lock_where_it_is_pasted() {
    let machine = Machine::new();
    let installed = machine.install_global();
    assert_eq!(
        installed.status.code(),
        Some(0),
        "the machine-global install failed:\n{}",
        text(&installed.stderr)
    );
    fs::remove_file(machine.global_lock_file()).expect("remove the global lock");
    machine.write_global_plan_text(AN_EMPTY_PLAN);

    let refused = machine.shell(
        "mpm-shadow install --global --frozen-lockfile",
        Place::Global,
    );
    assert_ne!(
        refused.status.code(),
        Some(0),
        "a frozen run with no lock refuses"
    );
    let printed: String = text(&refused.stderr);
    let remedy: String = a_refusal_holding_a_command(&printed);
    assert!(
        remedy.contains("-g") && remedy.contains("--no-frozen-lockfile"),
        "the machine-wide sentence names the machine's unfrozen run: {printed}"
    );

    let ran = machine.shell(&remedy, Place::Global);
    assert_eq!(
        ran.status.code(),
        Some(0),
        "`{remedy}` must run as printed in a fresh shell; it printed\n{}\n{}",
        text(&ran.stdout),
        text(&ran.stderr)
    );
    let lock: PathBuf = machine.global_lock_file();
    let written: String = fs::read_to_string(&lock).expect("the remedy wrote the global lock");
    let parsed = parse_lock(ScopeKind::Global, &written, "the lock the remedy wrote")
        .expect("the lock parses");
    assert!(
        parsed.lock.tools.is_empty(),
        "the plan declares no tool, so the lock written at {} names none: {written}",
        lock.display()
    );
}
