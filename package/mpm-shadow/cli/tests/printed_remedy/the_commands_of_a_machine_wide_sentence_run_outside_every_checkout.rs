//! What:
//! The controls that run each machine-wide sentence's command exactly where a person would paste it:
//! in a fresh shell outside every checkout,
//! over the disposable home `a_machine_with_both_scopes_installed` builds.
//! Why:
//! A sentence is the whole remedy a person is given,
//! and the defect this file holds was that the command it named was refused where it was pasted:
//! `mpm-shadow install` outside a checkout exits 2 with:
//! `no toolchain.plan.jsonc in <dir> or any parent directory`,
//! followed by three ways out of which the last is `or use --global`,
//! which is the second refusal issue 6402 reported
//! (M-2 of the second-pass read of `0.2.7-alpha.31`).
//! The three states here are the ones this home can build:
//! a run that judged a recorded `rustup` install and could not read the host tuple,
//! a `rustup-components` row whose channel this host does not hold,
//! and a machine-global launcher whose record leads back to itself.
//! These three are the machine-wide sentences whose every command runs outside every checkout,
//! which is what the two assertions below hold:
//! a sentence here may not name a command without the scope word.
//! The fourth machine-wide sentence,
//! the one printed for an old copy whose cargo record outranks the managed version,
//! is held in `tests/old_copies/the_printed_steps_remove_the_old_copy_machine_wide.rs` and not here,
//! because it names one command a person runs inside a checkout,
//! which is the stated exception the README's "The scope word of a printed command" gives:
//! a machine-wide sentence may name a checkout's command when it says "inside a checkout"
//! and no machine-wide command does that work.
//! That file holds the words so placed and runs each command where they say it belongs,
//! and this file's `assert_they_run_as_printed` would refuse the same sentence by design.
//! The program a sentence names for a `rustup` question is a stand-in that refuses every call,
//! so no claim here rests on the real `rustup`'s output and no control downloads a toolchain.
//! Nothing here reads or writes the real `~/.config` or `~/.local` or `~/.cargo` or `~/.rustup`.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // printed_remedy/the_commands_of_a_machine_wide_sentence_run_outside_every_checkout.test.ts
//! const printed = text(refused.stderr);
//! for (const command of commandsPrintedIn(printed)) {
//!   expect(machine.shell(command, Place.Global).status).toBe(0);
//! }
//! ```

use crate::a_machine_with_both_scopes_installed::{
    Machine,
    Place,
};
use crate::text;

/// The channel the components control's row names,
/// which no toolchain on any machine is installed as.
const A_CHANNEL_NOBODY_HAS: &str = "the-channel-this-control-invented";

/// What:
/// Every command a printed sentence names,
/// in the order the sentence prints them.
/// Why:
/// The defect was in the command and not in the words around it,
/// so a control has to read the command out of the text and run that,
/// and a sentence that names two commands is held for both.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function commandsPrintedIn(sentence: string): string[] {
///   return [...sentence.matchAll(/`((?:mpm-shadow|mpm) [a-z][^`]*)`/g)].map((found) => found[1]);
/// }
/// ```
fn commands_printed_in(sentence: &str) -> Vec<String> {
    let mut commands: Vec<String> = Vec::new();
    let mut rest: &str = sentence;
    while let Some(open) = rest.find('`') {
        let after_open: &str = &rest[open + 1..];
        let Some(close) = after_open.find('`') else {
            break;
        };
        let span: &str = &after_open[..close];
        let names_a_command: bool = span.starts_with("mpm-shadow ") || span.starts_with("mpm ");
        if names_a_command {
            commands.push(span.to_string());
        }
        rest = &after_open[close + 1..];
    }
    return commands;
}

/// What:
/// The line of `printed` that holds `word`,
/// which is the sentence a control is about.
/// Why:
/// A run prints several sentences and one of them is the remedy under test,
/// so the command has to be read from that sentence and not from whichever came first.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const line = printed.split('\n').find((one) => one.includes(word)) ?? '';
/// ```
fn the_line_holding(
    printed: &str,
    word: &str,
) -> String {
    for line in printed.lines() {
        if line.contains(word) {
            return line.to_string();
        }
    }
    return String::new();
}

/// What:
/// Asserts that every command a sentence prints runs where it is pasted,
/// in a fresh shell outside any checkout.
/// Why:
/// The exit status is the whole answer:
/// a command that reaches this tool's own plan and does its work exits 0,
/// and the refusal this rule exists for exits 2 with the words issue 6402 quoted.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// for (const command of commands) expect(machine.shell(command, Place.Global).status).toBe(0);
/// ```
fn assert_they_run_as_printed(
    machine: &Machine,
    printed: &str,
) {
    let commands: Vec<String> = commands_printed_in(printed);
    assert!(
        !commands.is_empty(),
        "the sentence names a command a person pastes: {printed}"
    );
    for command in commands {
        assert!(
            command.contains("-g") || command.contains("--global"),
            "the machine-wide sentence names the machine-wide command: {command} in {printed}"
        );
        let ran = machine.shell(&command, Place::Global);
        assert_eq!(
            ran.status.code(),
            Some(0),
            "`{command}` must run as printed in a fresh shell outside any checkout; it printed\n{}\n{}",
            text(&ran.stdout),
            text(&ran.stderr)
        );
    }
}

/// What:
/// The words this tool answers a run outside every checkout with,
/// which is the refusal this rule exists for.
/// Why:
/// A command that reaches the machine-wide plan does its own work and may fail at it,
/// and a command that reached no plan exits 2 with these words instead.
const A_REFUSAL_FOR_WANT_OF_A_SCOPE: &str = "no toolchain.plan.jsonc in";

/// What:
/// Asserts that every command a sentence prints read the machine-wide plan where it is pasted,
/// even when its own work then fails.
/// Why:
/// One state here is a row this host cannot satisfy,
/// so `install -g` reaches the plan and reports a failed step;
/// what the rule holds is that the command is not refused for want of a scope,
/// and the tool's own install lines are what proves it read the machine's plan.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const ran = machine.shell(command, Place.Global);
/// expect(text(ran.stderr)).not.toContain(A_REFUSAL_FOR_WANT_OF_A_SCOPE);
/// expect(text(ran.stdout) + text(ran.stderr)).toContain('toolchain install:');
/// ```
fn assert_they_reach_the_machines_plan(
    machine: &Machine,
    printed: &str,
) {
    let commands: Vec<String> = commands_printed_in(printed);
    assert!(
        !commands.is_empty(),
        "the sentence names a command a person pastes: {printed}"
    );
    for command in commands {
        let ran = machine.shell(&command, Place::Global);
        let both: String = format!("{}{}", text(&ran.stdout), text(&ran.stderr));
        assert!(
            !both.contains(A_REFUSAL_FOR_WANT_OF_A_SCOPE),
            "`{command}` must not be refused for want of a scope: {both}"
        );
        assert!(
            both.contains("toolchain install:"),
            "`{command}` read the machine-wide plan and did its own work: {both}"
        );
    }
}

#[test]
fn a_run_that_could_not_read_the_host_tuple_prints_a_command_that_runs_where_it_is_pasted() {
    let machine = Machine::new();
    let installed = machine.install_global();
    assert_eq!(
        installed.status.code(),
        Some(0),
        "the machine-global install failed:\n{}",
        text(&installed.stderr)
    );
    // What: the record `install --global` writes for a `rustup` row,
    // with one install that no current row asks for.
    // Why: such an entry is exactly what a run judges, and the host tuple decides about it,
    // which is the one question whose refusal prints the sentence under test.
    machine.write_global_record(&format!(
        "{{\"installs\":{{}},\"superseded\":[{{\"id\":\"rust\",\"scope\":\"{}\",\"route\":\"rustup-toolchain\",\"manager\":\"rustup\",\"package\":\"stable\",\"version\":\"stable\",\"programs\":[]}}]}}",
        machine.global_launcher_dir().display()
    ));

    // What: `list --global`, which judges the record and asks the host tuple before it names what a removal would do.
    // Why: `list` changes no state, and the line under test is printed by `install` and `prune --managers` as well,
    // from the same plan.
    let refused = machine.shell_without("mpm-shadow list --global", Place::Global, "rustup");
    let printed: String = format!("{}{}", text(&refused.stdout), text(&refused.stderr));
    assert!(
        printed.contains("could not be read"),
        "the run needed the host tuple and could not read it: {printed}"
    );
    let sentence: String = the_line_holding(&printed, "kept every rustup toolchain");
    assert!(!sentence.is_empty(), "the sentence was printed: {printed}");
    assert_they_run_as_printed(&machine, &sentence);
}

#[test]
fn a_components_row_whose_toolchain_is_not_installed_prints_a_command_that_runs_where_it_is_pasted()
{
    let machine = Machine::new();
    let installed = machine.install_global();
    assert_eq!(
        installed.status.code(),
        Some(0),
        "the machine-global install failed:\n{}",
        text(&installed.stderr)
    );
    machine.provide_rustup_without_toolchains();
    // What: a machine-global plan and lock whose only row is a `rustup-components` row for a channel no machine has.
    // Why: `list` reads such a row from `rustup` itself,
    //  and a listing that names no toolchain for the channel is the state whose line names the install.
    let plan: String = format!(
        "{{\n  \"schemaVersion\": 1,\n  \"tools\": {{\n    \"rust\": {{\n      \"request\": \"rust@{A_CHANNEL_NOBODY_HAS}\",\n      \"route\": \"rustup-components\",\n      \"packageId\": \"{A_CHANNEL_NOBODY_HAS}\",\n      \"options\": {{ \"rustComponents\": [\"clippy\"] }}\n    }}\n  }}\n}}\n"
    );
    machine.write_global_plan_text(&plan);
    let row: String = format!(
        "\"rust\":{{\"request\":\"rust@{A_CHANNEL_NOBODY_HAS}\",\"version\":\"{A_CHANNEL_NOBODY_HAS}\",\"route\":\"rustup-components\",\"packageId\":\"{A_CHANNEL_NOBODY_HAS}\",\"env\":{{}},\"options\":{{\"rustComponents\":[\"clippy\"]}},\"artifacts\":{{}}}}"
    );
    machine.write_a_global_lock_with(&row);

    let listed = machine.shell("mpm-shadow list --global", Place::Global);
    let printed: String = format!("{}{}", text(&listed.stdout), text(&listed.stderr));
    assert!(
        printed.contains(A_CHANNEL_NOBODY_HAS),
        "the row the control wrote is what `list` read: {printed}"
    );
    let sentence: String = the_line_holding(&printed, "is not installed");
    assert!(
        !sentence.is_empty(),
        "the line for a toolchain this host does not hold was printed: {printed}"
    );
    assert_they_reach_the_machines_plan(&machine, &sentence);
}

#[test]
fn a_machine_global_launcher_whose_record_leads_back_prints_a_command_that_runs_where_it_is_pasted()
{
    let machine = Machine::new();
    let installed = machine.install_global();
    assert_eq!(
        installed.status.code(),
        Some(0),
        "the machine-global install failed:\n{}",
        text(&installed.stderr)
    );
    // What: a launcher in the machine-global launcher directory whose record names the launcher itself,
    // and says it belongs to the machine-wide scope.
    // Why: a record that leads back to its launcher is refused before anything is started,
    //  and until this control existed the refusal named `mpm install` in the tree,
    //  which a machine-global launcher has no checkout for.
    let launcher: std::path::PathBuf = machine.place_a_launcher(
        "mpm",
        &machine.global_launcher_dir().join("mpm"),
        "mpm-shadow",
        "global",
        &machine.global_lock_file(),
    );
    let refused = machine.run_program(&launcher, Place::Global);
    let printed: String = format!("{}{}", text(&refused.stdout), text(&refused.stderr));
    assert!(
        printed.contains("leads back to itself"),
        "the launcher refused to start itself: {printed}"
    );
    let sentence: String = the_line_holding(&printed, "leads back to itself");
    assert!(
        !commands_printed_in(&sentence)
            .iter()
            .any(|command| return command.starts_with("mpm install")),
        "a machine-global launcher names no checkout's install: {sentence}"
    );
    // What: that the sentence names this launcher's own record rather than a tree's,
    // which is what makes the command above the one to run.
    // Why: the record and the command have to be about the same installation.
    assert!(
        sentence.contains(&launcher.display().to_string()),
        "the refusal names the record it is about: {sentence}"
    );
    // What: that the record the sentence names is the one this control wrote and the lock it names is the machine's.
    // Why: a refusal about another record would name another command, so the two facts belong together.
    //  They are read before the sentence's own command runs, because that command is an `install` and an
    //  `install` retires a launcher, its record and its links when the lock declares no tool for them
    //  (issue 6431), which is what this fixture's machine-global lock does with a launcher named `mpm`.
    assert!(
        launcher.with_extension("launch").exists(),
        "the launcher's record is beside it: {}",
        launcher.with_extension("launch").display()
    );
    assert!(
        machine.global_lock_file().exists(),
        "the machine-global lock the record names exists: {}",
        machine.global_lock_file().display()
    );
    assert_they_run_as_printed(&machine, &sentence);
}
