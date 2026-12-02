//! What:
//! The other half of the machine-wide arm's control:
//! a machine-wide `install` in a disposable home,
//! outside every checkout,
//! whose cargo record does not put the old copy above the managed one must name no upgrade at all,
//! must move the link a person already has to the managed copy,
//! and must still keep the copy,
//! because a machine-wide run searches no checkout.
//! Why:
//! Without this half a control could not tell a run that decides the branch
//! from one that keeps every old copy in a machine-wide run and prints the reason anyway;
//! the record is the only thing that differs between the two halves,
//! so the two runs together hold that the sentence is decided by the comparison.
//! Measured on 2026-12-01 by the run this file belongs to:
//! `install --global --frozen-lockfile` exits 0,
//! `~/.local/bin/git` names `<managed root>/current/bin/cli-git-native`,
//! and the copy stays with the sentence about the checkouts.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! // old_copies/a_machine_wide_run_moves_the_link_when_the_record_does_not_outrank.test.ts
//! for (const record of [MANAGED, undefined]) {
//!   const fixture = Fixture.new();
//!   fixture.writeTheMachinesPlanAndLock();
//!   if (record !== undefined) fixture.writeCargoRecord(record);
//!   ...
//!   expect(text(installed.stdout)).not.toContain("cargo's record says it is");
//!   expect(text(installed.stdout)).not.toContain('set the request of');
//!   expect(fs.readlinkSync(localGit)).toBe(managedCopy);
//! }
//! ```

use std::fs;

use crate::{
    Fixture,
    make_link,
    text,
};

/// The version the fixture's finished managed copy is at,
/// which is also the version the lock pins.
const MANAGED: &str = "0.4.5";

/// What:
/// Runs one machine-wide install over a fixture whose cargo record names `record`,
/// and holds everything both arms of this control agree on.
/// Why:
/// The two arms differ in one file only,
/// so the run and its assertions live in one place and the caller decides the record.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function installAndRead(record: string | undefined): { printed: string; localGit: string; fixture: Fixture }
/// ```
fn install_and_read(record: Option<&str>) -> (Fixture, String, std::path::PathBuf) {
    let fixture = Fixture::new();
    fixture.write_the_machines_plan_and_lock();
    if let Some(version) = record {
        fixture.write_cargo_record(version);
    }
    let local_git = fixture.home().join(".local/bin/git");
    make_link(&local_git, &fixture.old_copy());
    let installed = fixture.run_global(&["install", "--global", "--frozen-lockfile"]);
    let printed: String = format!("{}{}", text(&installed.stdout), text(&installed.stderr));
    assert_eq!(
        installed.status.code(),
        Some(0),
        "a machine-wide install that moves a link exits 0: {printed}"
    );
    return (fixture, printed, local_git);
}

#[test]
fn a_machine_wide_run_moves_the_link_when_the_record_does_not_outrank_the_managed_copy() {
    // What: the two records that do not outrank a managed 0.4.5: one naming the same version, and no record at all.
    // Why: the branch fires on `Ordering::Greater` alone, so a record that ties is the case a `>=` would get wrong,
    //  and a copy with no record is what the retired sync left most often.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // for (const record of [MANAGED, undefined]) { ... }
    // ```
    for record in [Some(MANAGED), None] {
        let (fixture, printed, local_git) = install_and_read(record);
        assert!(
            !printed.contains("cargo's record says it is")
                && !printed.contains("set the request of"),
            "a record at {record:?} does not outrank the managed {MANAGED}, so no upgrade is named: {printed}"
        );
        assert!(
            !printed.contains("`mpm update") && !printed.contains("`mpm-shadow update"),
            "and no update of either scope either: {printed}"
        );
        assert!(
            printed.contains("a global install does not search the repository's checkouts"),
            "the copy stays for the reason a machine-wide run has, and says it: {printed}"
        );
        assert_eq!(
            fs::read_link(&local_git).expect("the link is still a link"),
            fixture.managed_root().join("current/bin/cli-git-native"),
            "the link a person has moves to the managed copy: {printed}"
        );
        assert!(
            fs::symlink_metadata(fixture.old_copy()).is_ok(),
            "and the copy itself stays, because no checkout was searched"
        );
    }
}
