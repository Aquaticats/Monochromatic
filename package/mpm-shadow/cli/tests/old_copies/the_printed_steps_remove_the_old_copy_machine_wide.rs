//! What:
//! The control for the machine-wide arm of the old-copy sentence:
//! a machine-wide `install` in a disposable home,
//! outside every checkout,
//! reads a cargo record that puts the old copy above the managed one,
//! and prints the steps that get rid of it;
//! this test runs those steps as printed and holds that the old copy is gone.
//! Why:
//! The sentence a `--global` run printed named one command,
//! `` `mpm-shadow update -g <tool id>` ``,
//! and that command moves nothing while the plan pins the managed version:
//! the lock keeps a pinned entry and answers `toolchain.lock.json is already current`.
//! It also installs nothing and removes no copy,
//! because only `install` reaches the old copies.
//! So the sentence has to name the edit of the plan,
//! the update and the install that follow it.
//! Measured on 2026-12-01 by the round this file belongs to,
//! over a home laid out the way this fixture lays one out:
//! the old sentence's command exited 0 with `pinned cargo:monochromatic-git-policy-cli`
//! and the line `toolchain update: toolchain.lock.json is already current`,
//! and the copy and its link were where they were.
//! The commands come from the printed text and not from this file;
//! the edit of the plan is the one the sentence names,
//! made here from the fixture's own paths.
//! One of those commands carries no scope word,
//! because no machine-wide command removes an old copy:
//! a checkout's install does,
//! which is the exception the README's "The scope word of a printed command" gives.
//! This test decides where a command runs by the scope word it carries and by nothing else about the sentence,
//! and it also holds that the words beside that command say the same thing,
//! "inside a checkout",
//! because those words are what the exception rests on.
//! The check is written against those words and not against the sentence's other words,
//! so a round that rewrites the sentence to name commands only keeps it true.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // tests/old_copies/the_printed_steps_remove_the_old_copy_machine_wide.test.ts
//! const fixture = Fixture.new();
//! fixture.writeTheMachinesPinnedPlanAndLock(MANAGED);
//! fixture.writeCargoRecord(NEWER);
//! makeLink(fixture.localGit(), fixture.oldCopy());
//! const printed = text(fixture.runGlobal(['install', '--global', '--frozen-lockfile']).stdout);
//! const sentence = theLineHolding(printed, "cargo's record says it is");
//! expect(sentence).toContain(fixture.machinePlanFile());
//! fixture.writeTheMachinesPlanAskingFor(NEWER);
//! for (const command of commandsPrintedIn(sentence)) {
//!   const machineWide = command.includes('-g') || command.includes('--global');
//!   const where = machineWide ? fixture.elsewhere() : fixture.work();
//!   if (!machineWide) expect(sentence).toContain(`\`${command}\` inside a checkout`);
//!   expect(fixture.shellIn(where, command).status).toBe(0);
//! }
//! expect(existsSync(fixture.oldCopy())).toBe(false);
//! ```

use std::fs;

use crate::{
    Fixture,
    commands_printed_in,
    make_link,
    text,
    the_line_holding,
};

/// The version the fixture's managed copy is at,
/// which its machine-wide lock pins.
const MANAGED: &str = "0.4.5";

/// The version cargo's record names for the old copy,
/// above `MANAGED` by `compare_versions`,
/// which is what makes the sentence print at all.
const NEWER: &str = "0.4.6";

#[test]
fn the_machine_wide_sentence_steps_remove_the_old_copy() {
    let fixture = Fixture::new();
    fixture.lay_out_the_programs();
    fixture.write_the_machines_pinned_plan_and_lock(MANAGED);
    fixture.write_cargo_record(NEWER);
    let local_git = fixture.home().join(".local/bin/git");
    make_link(&local_git, &fixture.old_copy());

    let installed = fixture.run_global(&["install", "--global", "--frozen-lockfile"]);
    // What: everything the run printed, from both streams.
    // Why: a kept copy is a warning in the report, and the report is on standard output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed = text(installed.stdout) + text(installed.stderr);
    // ```
    let printed: String = format!("{}{}", text(&installed.stdout), text(&installed.stderr));
    assert_eq!(
        installed.status.code(),
        Some(0),
        "a kept copy is a warning and not a failure: {printed}"
    );
    let sentence: String = the_line_holding(&printed, "cargo's record says it is");
    assert!(
        !sentence.is_empty(),
        "the run judged the fixture's old copy and said why it stays: {printed}"
    );

    // What: the two facts the sentence's first step needs: the file people edit and the version to ask for.
    // Why: without them the step cannot be taken, and the command that follows moves nothing.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(sentence).toContain(fixture.machinePlanFile());
    // expect(sentence).toContain(NEWER);
    // ```
    assert!(
        sentence.contains(&fixture.machine_plan_file().display().to_string()),
        "the sentence names the machine's plan, the file a person edits: {sentence}"
    );
    assert!(
        sentence.contains(NEWER),
        "the sentence names the version the plan has to ask for: {sentence}"
    );

    // What: the edit of the plan, which is the step the sentence's own words ask for.
    // Why: the lock keeps a pinned entry, so a command alone cannot move it past the pin.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // fixture.writeTheMachinesPlanAskingFor(NEWER);
    // ```
    fixture.write_the_machines_plan_asking_for(NEWER);

    let commands: Vec<String> = commands_printed_in(&sentence);
    assert!(
        !commands.is_empty(),
        "the sentence names the commands a person runs: {sentence}"
    );
    for command in &commands {
        // What: whether this command is a machine-wide one, which is whether it carries the scope word.
        // Why: the scope word is what a machine-wide command is, and the one command here without it is a
        //  checkout's, so this decides both where the command runs and which words the sentence owes it.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const machineWide = command.includes('-g') || command.includes('--global');
        // ```
        let machine_wide: bool = command.contains("-g") || command.contains("--global");
        if !machine_wide {
            // What: the words beside the command, which are the sentence's own answer to where it belongs.
            // Why: the command's flag is a fact about the command and not about the sentence,
            //  and a person reads the sentence: a machine-wide sentence may name a checkout's command only when it
            //  says "inside a checkout" beside it, and those words are what lets the copy go.
            //
            // In TS you'd write (pseudocode):
            // ```ts
            // expect(sentence).toContain(`\`${command}\` inside a checkout`);
            // ```
            let place_the_sentence_gives: String = format!("`{command}` inside a checkout");
            assert!(
                sentence.contains(&place_the_sentence_gives),
                "the sentence says where `{command}` belongs, in the words beside the command: {sentence}"
            );
        }
        // What: where this command belongs: the machine-wide ones outside every checkout, and the one
        //  without the scope word inside a checkout, which is what those words say it is for.
        // Why: a machine-wide run searches no checkout, so the copy is removed by a checkout's own install.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // const where = machineWide ? fixture.elsewhere() : fixture.work();
        // ```
        let directory: std::path::PathBuf = if machine_wide {
            fixture.elsewhere()
        } else {
            fixture.work()
        };
        let ran = fixture.shell_in(&directory, command);
        assert_eq!(
            ran.status.code(),
            Some(0),
            "`{command}`, run as printed in {}, printed\n{}\n{}",
            directory.display(),
            text(&ran.stdout),
            text(&ran.stderr)
        );
    }

    assert!(
        fs::symlink_metadata(fixture.old_copy()).is_err(),
        "the steps the sentence prints remove the old copy: {printed}"
    );
    assert!(
        fs::symlink_metadata(&local_git)
            .expect("the link is still there")
            .file_type()
            .is_symlink(),
        "the link stays a link, now to the managed copy"
    );
    let target = fs::canonicalize(&local_git).expect("the link resolves to a program");
    assert!(
        target.starts_with(fixture.home().join(".local/share/monochromatic-dev")),
        "the link names a managed copy: {}",
        target.display()
    );
}
