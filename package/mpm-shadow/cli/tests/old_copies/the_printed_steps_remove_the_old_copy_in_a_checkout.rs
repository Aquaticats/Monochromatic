//! What:
//! The control for the checkout's arm of the old-copy sentence:
//! an `install` in a disposable checkout reads a cargo record that puts the old copy above
//! the managed one,
//! prints the steps that get rid of it,
//! and this test runs those steps as printed and holds that the old copy is gone.
//! Why:
//! The checkout's sentence named one command,
//! `` `mpm update <tool id>` ``,
//! and that command moves nothing while the plan pins the managed version:
//! the lock keeps a pinned entry and answers `toolchain.lock.json is already current`.
//! It also installs nothing and removes no copy,
//! because only `install` reaches the old copies.
//! So the sentence has to name the edit of the plan and the install that follows it.
//! Measured on 2026-12-01 by the round this file belongs to,
//! over a home laid out the way this fixture lays one out:
//! the old sentence's command exited 0 with `pinned cargo:monochromatic-git-policy-cli` and
//! `toolchain update: toolchain.lock.json is already current`,
//! and the copy and its link were where they were.
//! The commands come from the printed text and not from this file.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // old_copies/the_printed_steps_remove_the_old_copy_in_a_checkout.test.ts
//! const fixture = Fixture.new();
//! fixture.layOutThePrograms();
//! fixture.writeTheTreesPinnedPlanAndLock(MANAGED);
//! fixture.writeCargoRecord(NEWER);
//! makeLink(fixture.localGit(), fixture.oldCopy());
//! const printed = text(fixture.run(['install']).stdout);
//! const sentence = theLineHolding(printed, "cargo's record says it is");
//! expect(sentence).toContain(fixture.treePlanFile());
//! fixture.writeTheTreesPlanAskingFor(NEWER);
//! for (const command of commandsPrintedIn(sentence)) {
//!   expect(fixture.shellIn(fixture.work(), command).status).toBe(0);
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
/// which the checkout's lock pins.
const MANAGED: &str = "0.4.5";

/// The version cargo's record names for the old copy,
/// above `MANAGED` by `compare_versions`,
/// which is what makes the sentence print at all.
const NEWER: &str = "0.4.6";

#[test]
fn the_checkouts_sentence_steps_remove_the_old_copy() {
    let fixture = Fixture::new();
    fixture.lay_out_the_programs();
    fixture.write_the_trees_pinned_plan_and_lock(MANAGED);
    fixture.write_cargo_record(NEWER);
    let local_git = fixture.home().join(".local/bin/git");
    make_link(&local_git, &fixture.old_copy());

    let installed = fixture.run(&["install"]);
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
    // expect(sentence).toContain(fixture.treePlanFile());
    // expect(sentence).toContain(NEWER);
    // ```
    assert!(
        sentence.contains(&fixture.tree_plan_file().display().to_string()),
        "the sentence names this tree's plan, the file a person edits: {sentence}"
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
    // fixture.writeTheTreesPlanAskingFor(NEWER);
    // ```
    fixture.write_the_trees_plan_asking_for(NEWER);

    let commands: Vec<String> = commands_printed_in(&sentence);
    assert!(
        !commands.is_empty(),
        "the sentence names the commands a person runs: {sentence}"
    );
    for command in &commands {
        // What: every command a checkout's sentence names runs in that checkout.
        // Why: the sentence is printed by a run in this tree and everything it names is that tree's.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // expect(fixture.shellIn(fixture.work(), command).status).toBe(0);
        // ```
        let ran = fixture.shell_in(&fixture.work(), command);
        assert_eq!(
            ran.status.code(),
            Some(0),
            "`{command}`, run as printed in the checkout, printed\n{}\n{}",
            text(&ran.stdout),
            text(&ran.stderr)
        );
    }

    assert!(
        fs::symlink_metadata(fixture.old_copy()).is_err(),
        "the steps the sentence prints remove the old copy: {printed}"
    );
    let target = fs::canonicalize(&local_git).expect("the link resolves to a program");
    assert!(
        target.starts_with(fixture.home().join(".local/share/monochromatic-dev")),
        "the link names a managed copy: {}",
        target.display()
    );
}
