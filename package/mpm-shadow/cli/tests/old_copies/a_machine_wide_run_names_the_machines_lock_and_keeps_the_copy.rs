//! What:
//! The control for the machine-wide arm of `old_copies::precondition_reason`:
//! a machine-wide `install` in a disposable home,
//! outside every checkout,
//! reads a cargo record that puts the old copy above the managed one,
//! and must keep the copy,
//! leave the link where it is,
//! and name the sentence's own steps:
//! the machine's own `update` with the copy's version,
//! the machine's own install,
//! and the checkout's install that removes the copy.
//! Why:
//! That arm is the one place a machine-wide run's sentence must name another scope's command,
//! because a machine-wide install searches no checkout and so never removes the copy itself.
//! It named "this tree's lock" and the checkout's `` `chromapm update <tool id>` `` before this,
//! and `mpm` outside a checkout is the real mpm,
//! which refuses `update -g` as its own verb
//! (`README.md`,
//! "the machine-wide `mpm` is the real mpm").
//! Measured on 2026-12-01 by the run this file belongs to:
//! the sentence printed is the one `expected_sentence` holds,
//! and the copy and its link are where they were.
//! The sentence names commands only since the round of 2026-12-01 that gave `update` a version,
//! so it names neither the machine's plan file nor an edit a person makes by hand.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // old_copies/a_machine_wide_run_names_the_machines_lock_and_keeps_the_copy.test.ts
//! test('a machine-wide run names the machine lock', () => {
//!   const fixture = Fixture.new();
//!   fixture.writeTheMachinesPlanAndLock();
//!   fixture.writeCargoRecord(NEWER);
//!   makeLink(fixture.localGit(), fixture.oldCopy());
//!   const installed = fixture.runGlobal(['install', '--global', '--frozen-lockfile']);
//!   expect(installed.status.code()).toBe(0);
//!   expect(text(installed.stdout)).toContain(expectedSentence());
//!   expect(fs.readlinkSync(fixture.localGit())).toBe(fixture.oldCopy());
//! });
//! ```

use std::fs;

use crate::{
    Fixture,
    make_link,
    text,
};

/// The tool id the fixture's lock declares,
/// which the sentence names so a person moves one row of the machine's lock.
const TOOL_ID: &str = "cargo:monochromatic-git-policy-cli";

/// The version the fixture's finished managed copy is at,
/// which is also the version the lock pins.
const MANAGED: &str = "0.4.5";

/// The version cargo's record names for the old copy,
/// above `MANAGED` by `compare_versions`,
/// which is what makes the branch under test fire.
const NEWER: &str = "0.4.6";

/// What:
/// The whole reason the branch prints,
/// built from the same pieces the source builds it from:
/// the tool id with the copy's version on the machine-wide `update`,
/// the machine-wide install,
/// and the checkout's install with the words that place it.
/// Why:
/// A control on a sentence holds the sentence,
/// so a word moved in the source fails here by the word;
/// the comparison is exact,
/// so neither of the checkout's two spellings can pass as this one.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const sentence = `cargo's record says it is monochromatic-git-policy-cli ${NEWER}, newer than the managed ${MANAGED}; run \`chromapm update -g ${TOOL_ID}@${NEWER}\`, \`chromapm install -g\`, and then \`chromapm install\` inside a checkout, which is the run that removes this copy: a machine-wide install keeps it, because it does not search the checkouts`;
/// ```
fn expected_sentence() -> String {
    return format!(
        "cargo's record says it is monochromatic-git-policy-cli {NEWER}, newer than the managed {MANAGED}; \
         run `chromapm update -g {TOOL_ID}@{NEWER}`, `chromapm install -g`, and then `chromapm install` \
         inside a checkout, which is the run that removes this copy: a machine-wide install keeps it, because it \
         does not search the checkouts"
    );
}

#[test]
fn a_machine_wide_run_names_the_machines_lock_for_a_copy_its_record_says_is_newer() {
    let fixture = Fixture::new();
    fixture.write_the_machines_plan_and_lock();
    fixture.write_cargo_record(NEWER);
    let local_git = fixture.home().join(".local/bin/git");
    make_link(&local_git, &fixture.old_copy());

    let installed = fixture.run_global(&["install", "--global", "--frozen-lockfile"]);
    // What: the stream `install` writes its report to.
    // Why: a kept copy is a warning in that report, and the report is on standard output.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const printed = text(installed.stdout); // plus stderr, in case the run failed earlier
    // ```
    let printed: String = format!("{}{}", text(&installed.stdout), text(&installed.stderr));
    assert_eq!(
        installed.status.code(),
        Some(0),
        "a kept copy is a warning and not a failure: {printed}"
    );
    assert!(
        printed.contains(&format!(
            "old copy {} of {TOOL_ID} is kept",
            fixture.old_copy().display()
        )),
        "the run judged the fixture's old copy and kept it: {printed}"
    );
    assert!(
        printed.contains(&expected_sentence()),
        "the machine-wide run names the machine's commands and the checkout's install:\n{printed}"
    );
    assert!(
        !printed.contains("this tree's lock"),
        "a machine-wide run has no checkout's lock to name: {printed}"
    );
    assert!(
        !printed.contains(&format!("`chromapm update {TOOL_ID}")),
        "a machine-wide run names no command that is refused outside a checkout: {printed}"
    );
    assert!(
        fs::symlink_metadata(fixture.old_copy()).is_ok(),
        "the copy stays, because its record says it is newer than the managed one"
    );
    assert_eq!(
        fs::read_link(&local_git).expect("the link is still a link"),
        fixture.old_copy(),
        "no link moves when the copy is kept"
    );
}
