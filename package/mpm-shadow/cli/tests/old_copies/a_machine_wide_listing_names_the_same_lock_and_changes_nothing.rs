//! What:
//! The control for the other entry point of the same arm:
//! `list --global` reads the machine's plan and lock and prints the same sentence `install` would print,
//! and changes nothing on disk.
//! Why:
//! `precondition_reason` builds its sentence for `list` through `preview_lines` as well as for `install`,
//! and until this control existed nothing ran `list --global` over a home whose old copy its record outranks;
//! a sentence that is right in the install report and wrong in the listing is one a person reads before the change.
//! Measured on 2026-12-01 by the run this file belongs to:
//! the listing exits 0,
//! prints `chromapm list: warning: old copy <path> of <id> stays: ...` with the machine's words,
//! and leaves the copy,
//! the link and the machine's lock exactly as they were.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // old_copies/a_machine_wide_listing_names_the_same_lock_and_changes_nothing.test.ts
//! const listed = fixture.runGlobal(['list', '--global']);
//! expect(text(listed.stdout)).toContain('`chromapm update -g cargo:monochromatic-git-policy-cli` and `chromapm install -g`');
//! expect(fs.readFileSync(machineLock, 'utf8')).toBe(lockBefore);
//! ```

use std::fs;

use crate::{
    Fixture,
    make_link,
    text,
};

/// The tool id the fixture's lock declares.
const TOOL_ID: &str = "cargo:monochromatic-git-policy-cli";

/// The version cargo's record names for the old copy,
/// above the managed copy's `0.4.5`.
const NEWER: &str = "0.4.6";

#[test]
fn a_machine_wide_listing_names_the_same_lock_and_changes_nothing() {
    let fixture = Fixture::new();
    fixture.write_the_machines_plan_and_lock();
    fixture.write_cargo_record(NEWER);
    let local_git = fixture.home().join(".local/bin/git");
    make_link(&local_git, &fixture.old_copy());
    let machine_lock = fixture.machine_lock_file();
    let lock_before: String = fs::read_to_string(&machine_lock).expect("read the machine's lock");

    let listed = fixture.run_global(&["list", "--global"]);
    let printed: String = format!("{}{}", text(&listed.stdout), text(&listed.stderr));
    assert_eq!(
        listed.status.code(),
        Some(0),
        "an old copy is not drift, so the listing's status is unchanged: {printed}"
    );
    assert!(
        !printed.contains("no toolchain.plan.jsonc"),
        "the listing read the machine's plan: {printed}"
    );
    assert!(
        printed.contains(&format!(
            "chromapm list: warning: old copy {} of {TOOL_ID} stays",
            fixture.old_copy().display()
        )),
        "the listing names the copy the install report names: {printed}"
    );
    assert!(
        printed.contains(&format!(
            "`chromapm update -g {TOOL_ID}@{NEWER}`, `chromapm install -g`, and then `chromapm install` \
             inside a checkout"
        )),
        "the listing carries the machine's own arm of the sentence, which names commands only: {printed}"
    );
    assert!(
        !printed.contains("set the request"),
        "and no edit of the plan a person makes by hand: {printed}"
    );
    assert!(
        !printed.contains("this tree's lock")
            && !printed.contains(&format!("`chromapm update {TOOL_ID}")),
        "and none of a checkout's update spelling: {printed}"
    );
    assert_eq!(
        fs::read_to_string(&machine_lock).expect("read the machine's lock again"),
        lock_before,
        "the listing wrote nothing"
    );
    assert!(
        fs::symlink_metadata(fixture.old_copy()).is_ok(),
        "and removed nothing"
    );
    assert_eq!(
        fs::read_link(&local_git).expect("the link is still a link"),
        fixture.old_copy(),
        "and re-pointed nothing"
    );
}
