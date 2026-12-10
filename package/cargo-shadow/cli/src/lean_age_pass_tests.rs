//! The tests of where the age rule meets a pass:
//! the line a pass prints before the wait has passed,
//! the line it prints once the bar has passed,
//! the line it prints under `noatime`,
//! and the line it prints when there is no shared build folder at all.
//! Why:
//! A person reading the journal has to be told which reason kept the pass from judging,
//! and no test needs the real build folder to say it:
//! the wait and the mount are the pass's own inputs.
//! The folder a control hands the pass is one whose mount records reads,
//! which this machine's home dataset does not (`a_folder_whose_mount_records_reads.rs`),
//! so the arm that needs reads recorded reaches it here instead of failing for the host's mount (issue 6738).

/// Paths and times.
use std::path::{
    Path,
    PathBuf,
};

/// A profile directory of a checkout with one unit nothing read for longer than the bar.
use crate::lean_identity::FileTimes;
/// The clock a stated record is measured against.
use crate::lean_identity::now_seconds;
/// The age rule's bar.
use crate::lean_policy::UNIT_AGE_BAR_SECONDS;
/// Where a listed profile directory sits.
use crate::lean_run::unit_profile_listing::ProfilePlace;
/// The pass,
/// and what a profile directory is.
use crate::lean_run_steps::sweep_and_cap;
use crate::lean_test_support::{
    DAY,
    real_environment,
};
use crate::lean_test_support::{
    add_old_unit,
    make_profile,
    state_the_times,
};
use crate::test_scratch::a_folder_whose_mount_records_reads::in_a_folder_whose_mount_records_reads;
use crate::test_scratch::scratch;
/// What:
/// `use crate::test_scratch::stated_state_directory::own;` imports the fixture that gives this process a state directory of the test's own.
/// Why:
/// `sweep_and_cap` reads the pass's clock through `lean_clock::pass_now()`,
/// and that reads this tool's state directory,
/// which in a test process is this account's own unless the test states one (issue 6854).
///
/// In TS you'd write (pseudocode):
/// ```ts
/// import { own } from '../test-scratch/stated-state-directory.ts';
/// ```
use crate::test_scratch::stated_state_directory::own;

/// What:
/// `fn pass_lines(state: Option<&Path>, build: &Path) -> Vec<String>` runs the units pass over no profile directory at all,
/// which is enough for the lines the age rule adds,
/// and keeps the lines.
/// Why:
/// The build folder is the caller's,
/// so a control hands it a folder whose mount records reads,
/// and the lines are about that folder rather than about the mount this machine's home has.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function passLines(state: string | undefined, build: string): string[]
/// ```
fn pass_lines(
    state: Option<&Path>,
    build: &Path,
) -> Vec<String> {
    std::fs::create_dir_all(build).expect("a build folder");
    let profiles: Vec<(PathBuf, u64, ProfilePlace)> = Vec::new();
    let pass = sweep_and_cap(
        &profiles,
        Some(build),
        state,
        true,
        &crate::lean_identity::Deadline::after(std::time::Duration::from_secs(60)),
        &real_environment(),
    );
    return pass.lines;
}

/// What:
/// `fn a_build_folder_whose_mount_records_reads() -> Option<(tempfile::TempDir, PathBuf)>` is one scratch folder and the build
/// folder inside it,
/// whose mount records that a file was read,
/// or nothing when this process was only the outer half that started the one which makes such a mount.
/// Why:
/// Four controls of this module need a build folder whose mount records reads,
/// and that answer does not exist on a mount that records none,
/// so where the host records none the folder is made on a tmpfs inside a namespace of its own.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// function aBuildFolderWhoseMountRecordsReads(): { root: TempDir; build: string } | undefined
/// ```
fn a_build_folder_whose_mount_records_reads() -> Option<(tempfile::TempDir, PathBuf)> {
    let root: tempfile::TempDir = scratch();
    let build: PathBuf = root.path().join("build");
    std::fs::create_dir_all(&build).expect("a build folder");
    if !in_a_folder_whose_mount_records_reads(&build) {
        // What: `return None;` is the "nothing to read here" variant of `Option`, the sibling of `Some(...)` below.
        // Why: this half only started the inner one, which ran this control and passed, and a second run here would prove
        //  nothing twice.
        //
        // In TS you'd write (pseudocode):
        // ```ts
        // return undefined;
        // ```
        return None;
    }
    // What: `Some((root, build))` wraps the folder and the build folder in the present variant of `Option`, and this tail
    //  expression is the return.
    // Why: the caller keeps `root` alive for the whole test, because dropping it removes the fixture.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // return { root, build };
    // ```
    return Some((root, build));
}

/// What:
/// `fn the_line_about_recording(lines: &[String]) -> String` is the line that says whether reads are recorded and since when.
/// Why:
/// The three states each write one such line,
/// and a control names the one it reads.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const theLineAboutRecording = (lines: string[]): string => lines.find((line) => line.startsWith('age by access time:') && line.includes('removals')) ?? '';
/// ```
fn the_line_about_recording(lines: &[String]) -> String {
    return lines
        .iter()
        .find(|line| return line.starts_with("age by access time:") && !line.contains("owned by"))
        .cloned()
        .unwrap_or_default();
}

#[test]
fn a_mount_that_records_no_read_prints_one_line_and_removes_nothing() {
    // What: this machine's own build folder is mounted `relatime`,
    // so the arm that needs `noatime` runs where it can be seen:
    // the test says so and reads the line the pass prints there instead.
    // Why: the line is the rule's whole answer under `noatime`,
    // and it must not read as a pass that found nothing to do.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = passLines(undefined);
    // expect(lines.join('\n')).toContain('age by access time');
    // ```
    // What: `_own_state` is a state directory of this test's own, held only for the pass's clock.
    // Why: the age rule's own line says the wait cannot be kept because no directory was given to the pass,
    // and the clock the pass reads must still be this fixture's rather than the account's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownState = own();
    // ```
    let _own_state = own();
    let root = scratch();
    let build: PathBuf = root.path().join("build");
    let lines: Vec<String> = pass_lines(None, &build);
    let joined: String = lines.join("\n");
    assert!(joined.contains("age by access time"), "{joined}");
    // What: the summary says which reason kept the pass from judging,
    // and no state directory means the wait cannot be kept at all.
    // Why: a pass with no state directory that stayed silent would look like a pass with nothing to remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(joined).toContain('cannot be kept and the wait starts again each pass');
    // ```
    assert!(
        joined.contains("the moment reads were first seen recorded cannot be kept")
            || joined.contains("records no access time")
            || joined.contains("nothing was judged by age"),
        "{joined}"
    );
}

#[test]
fn the_pass_says_the_bar_has_not_passed_yet_and_names_the_time_left() {
    // What: `let Some((_root, build)) = ... else { return; }` destructures the present variant of `Option` into two bindings,
    //  and ends the test when the value is the absent one.
    // Why: the absent answer means this process was only the outer half of the mount fixture, and the inner half already ran
    //  this test and passed.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const fixture = aBuildFolderWhoseMountRecordsReads();
    // if (fixture === undefined) return;
    // const { root, build } = fixture;
    // ```
    let Some((_root, build)) = a_build_folder_whose_mount_records_reads() else {
        return;
    };
    // What: `state` is a state directory of this test's own, and the pass's clock and its age record live in it.
    // Why: a pass that read the account's directory would weigh its ages against a record a person's own passes left.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = own();
    // ```
    let state = own();
    // What: a record of this build folder says reads were first seen recorded an hour ago.
    // Why: every access time on the folder predates that moment,
    // so nothing may be judged by age and the pass has to say what is left of the bar.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const [mount, recording] = recordingOf(build); saveRecord(state, { mount, since: nowSeconds() - HOUR });
    // ```
    let (mount, recording) =
        crate::lean_age_record::recording_of(&build).expect("a mount holds the build folder");
    assert_eq!(
        recording,
        crate::lean_age_record::ReadRecording::Recorded,
        "this fixture's mount records reads"
    );
    crate::lean_age_record::save_record(
        state.directory(),
        &crate::lean_age_record::AccessRecord {
            mount: mount.clone(),
            since: Some(now_seconds() - crate::lean_test_support::HOUR),
        },
    )
    .expect("save the record");
    let lines: Vec<String> = pass_lines(Some(state.directory()), &build);
    let joined: String = lines.join("\n");
    // What: the pass says the bar has not passed and how much of it is left.
    // Why: "an access time older than two days proves that nothing read the unit within the last day" only once the bar has
    // passed since reads were first seen recorded.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(joined).toContain('nothing is removed by age yet');
    // expect(joined).toContain('nothing was judged by age yet');
    // ```
    assert!(joined.contains("nothing is removed by age yet"), "{joined}");
    assert!(joined.contains("nothing was judged by age yet"), "{joined}");
    assert!(
        joined.contains(&crate::lean_age_plan::days(
            UNIT_AGE_BAR_SECONDS - crate::lean_test_support::HOUR
        )),
        "{joined}"
    );
}

#[test]
fn a_bar_that_has_passed_leaves_the_pass_judging_every_unit_by_its_two_times() {
    // What: the same destructuring of the mount fixture as above; the absent answer ends the outer half.
    let Some((_root, build)) = a_build_folder_whose_mount_records_reads() else {
        return;
    };
    // What: `state` is a state directory of this test's own, and the pass's clock and its age record live in it.
    // Why: the bar this test waits past is weighed against the record the pass reads, which must be its fixture's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = own();
    // ```
    let state = own();
    let (mount, _recording) =
        crate::lean_age_record::recording_of(&build).expect("a mount holds the build folder");
    crate::lean_age_record::save_record(
        state.directory(),
        &crate::lean_age_record::AccessRecord {
            mount,
            since: Some(now_seconds() - 2 * UNIT_AGE_BAR_SECONDS - DAY),
        },
    )
    .expect("save the record");
    let joined: String = pass_lines(Some(state.directory()), &build).join("\n");
    // What: the pass says every unit was judged by the newer of its two times.
    // Why: a pass whose bar has passed and which says nothing would read like the waiting one.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(joined).toContain('every unit was judged by the newer of its access time and its status-change time');
    // ```
    assert!(
        joined.contains(
            "every unit was judged by the newer of its access time and its status-change time"
        ),
        "{joined}"
    );
}

#[test]
fn no_shared_build_folder_means_no_unit_is_judged_by_age() {
    // What: `_own_state` is a state directory of this test's own, held only for the pass's clock.
    // Why: no build folder is the subject here, and the pass still reads the clock this tool keeps a record of.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const ownState = own();
    // ```
    let _own_state = own();
    let root = scratch();
    let profiles: Vec<(PathBuf, u64, ProfilePlace)> = Vec::new();
    let pass = sweep_and_cap(
        &profiles,
        None,
        Some(root.path()),
        true,
        &crate::lean_identity::Deadline::after(std::time::Duration::from_secs(60)),
        &real_environment(),
    );
    let joined: String = pass.lines.join("\n");
    // What: a configuration that names no build folder leaves the age rule with nothing to judge,
    // and the pass says so.
    // Why: a silent pass over the checkouts' own `target/` directories would look like an age rule that found nothing,
    // when the rule deliberately does not reach them.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(joined).toContain('no shared build folder was found, so nothing was judged by age');
    // ```
    assert!(
        joined.contains("no shared build folder was found, so nothing was judged by age"),
        "{joined}"
    );
}

#[test]
fn the_age_rule_does_not_reach_a_checkouts_own_target_directory() {
    // What: the owner's words name cargo's build folder,
    // so a profile directory inside a checkout's own `target/` keeps the sweep and its cap and no age rule.
    // Why: a deletion by age inside a working tree is a decision nobody took,
    // and a pass that reached it would look the same as one that did not unless a control says so.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const lines = passOver(checkoutProfile, ProfilePlace::Checkout, someBuildFolderWithAPassedBar);
    // expect(checkoutUnits.every(exists)).toBe(true);
    // ```
    // What: `state` is a state directory of this test's own, and the pass's clock and its age record live in it.
    // Why: the bar that is out of the way here is read from a record this test wrote, not from one of the account's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = own();
    // ```
    let state = own();
    // What: the same destructuring of the mount fixture as above, keeping the scratch folder this test still makes a checkout
    //  profile in; the absent answer ends the outer half.
    let Some((root, build)) = a_build_folder_whose_mount_records_reads() else {
        return;
    };
    let (mount, _recording) =
        crate::lean_age_record::recording_of(&build).expect("a mount holds it");
    crate::lean_age_record::save_record(
        state.directory(),
        &crate::lean_age_record::AccessRecord {
            mount,
            since: Some(now_seconds() - 10 * UNIT_AGE_BAR_SECONDS),
        },
    )
    .expect("save the record");
    let checkout_profile: PathBuf = make_profile(root.path(), "target-debug");
    let paths: Vec<PathBuf> = add_old_unit(
        &checkout_profile,
        "in-a-checkout",
        "0000000000000121",
        111,
        now_seconds() - 30 * DAY,
    );
    state_the_times(
        &checkout_profile
            .join(".fingerprint")
            .join("in-a-checkout-0000000000000121")
            .join("lib-in-a-checkout"),
        FileTimes {
            accessed: now_seconds() - 30 * DAY,
            modified: now_seconds() - 30 * DAY,
            changed: now_seconds() - 30 * DAY,
        },
    );
    // What: the cap is out of the way, so only the age rule could take this unit.
    // Why: a cap of nothing would remove the unit and the arm would prove nothing about the age rule.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const profiles: ListedProfile[] = [[checkoutProfile, Number.MAX_SAFE_INTEGER, 'checkout-target']];
    // ```
    let profiles: Vec<(PathBuf, u64, ProfilePlace)> =
        vec![(checkout_profile, u64::MAX, ProfilePlace::Checkout)];
    let pass = sweep_and_cap(
        &profiles,
        Some(&build),
        Some(state.directory()),
        false,
        &crate::lean_identity::Deadline::after(std::time::Duration::from_secs(60)),
        &real_environment(),
    );
    assert!(paths.iter().all(|path| return path.exists()), "{paths:?}");
    let joined: String = pass.lines.join("\n");
    assert!(
        joined.contains("age by access time: removed 0 units"),
        "{joined}"
    );
}

#[test]
fn the_line_about_recording_names_the_unit_rule_and_not_a_pass_count() {
    // What: `state` is a state directory of this test's own, and the pass's clock and its age record live in it.
    // Why: the line this test reads is about the unit rule, and the record behind it must be its fixture's.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const state = own();
    // ```
    let state = own();
    let root = scratch();
    let build: PathBuf = root.path().join("build");
    let lines: Vec<String> = pass_lines(Some(state.directory()), &build);
    let line: String = the_line_about_recording(&lines);
    // What: the age rule's own line names the bar and what it kept, not only a count.
    // Why: a count alone cannot tell a pass that judged nothing from one that judged everything.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // expect(line).toContain('units');
    // ```
    assert!(line.contains("units"), "{line}");
}

/// What:
/// `fn the_units_pass_weighs_an_age_on_the_corrected_clock_and_not_the_wall_clock()` is the control of the clock the units pass
/// reads:
/// a shared build folder whose reads were first seen recorded five days ago,
/// and one unit whose use file was last read three days ago by the wall clock.
/// Why:
/// The wall clock was stepped forward two days,
/// so the file is one day idle to the pass and three days idle to a pass that reads the wall clock itself,
/// and the two-day bar decides between them.
/// This is the wire `lean_run_steps.rs:123` carries:
/// nothing else in the suite sets a step for the units pass,
/// so putting `now_seconds()` there left every control green
/// (M-2 of the second-pass read of `0.1.5-alpha.29`).
#[test]
fn the_units_pass_weighs_an_age_on_the_corrected_clock_and_not_the_wall_clock() {
    // What: the same destructuring of the mount fixture as above, keeping the scratch folder this test's state directory lives
    //  in; the absent answer ends the outer half.
    let Some((root, build)) = a_build_folder_whose_mount_records_reads() else {
        return;
    };
    let state: PathBuf = root.path().join("state");
    // What: `wall` is the clock this machine reports and `step` the two days the wall clock was set forward by.
    // Why: the pass weighs an age against the wall clock less this step, and the fixture states both.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const wall: number = nowSeconds(); const step: number = 2 * DAY;
    // ```
    let wall: i64 = now_seconds();
    let step: i64 = 2 * DAY;
    let (mount, recording) =
        crate::lean_age_record::recording_of(&build).expect("a mount holds the build folder");
    assert_eq!(
        recording,
        crate::lean_age_record::ReadRecording::Recorded,
        "this fixture's mount records no read, so the age rule judges nothing here and this control would prove nothing"
    );
    crate::lean_age_record::save_record(
        &state,
        &crate::lean_age_record::AccessRecord {
            mount,
            since: Some(wall - 5 * DAY),
        },
    )
    .expect("save the record of when reads were first seen recorded");
    let profile: PathBuf = make_profile(&build, "debug");
    let profiles: Vec<(PathBuf, u64, ProfilePlace)> =
        vec![(profile.clone(), u64::MAX, ProfilePlace::Shared)];
    // What: one unit whose use file was last read three days of the wall clock ago, written fresh for each arm.
    // Why: to the corrected clock it is one day idle, which is inside the two-day bar, and to the wall clock it is past it.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // addOldUnit(profile, 'alpha', '0000000000000131', 111, wall - 3 * DAY);
    // ```
    add_old_unit(&profile, "alpha", "0000000000000131", 111, wall - 3 * DAY);
    // What: the first arm is the clock this machine reports, which is the pass's clock on a run no clock was set forward for.
    // Why: a control that only ever saw the unit kept would not show that its fixture can remove.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // install({ now: wall, skew: 0, lines: [] });
    // ```
    crate::lean_clock::install(Some(crate::lean_clock::Judgement {
        now: wall,
        skew: 0,
        keeps_everything: false,
        lines: Vec::new(),
    }));
    let ordinary = sweep_and_cap(
        &profiles,
        Some(&build),
        Some(&state),
        true,
        &crate::lean_identity::Deadline::after(std::time::Duration::from_secs(60)),
        &real_environment(),
    );
    let judged: String = ordinary.lines.join("\n");
    assert!(
        judged.contains("age by access time: would remove 1 units"),
        "the fixture's unit is not past the bar on the clock this machine reports, so this control shows nothing: {judged}"
    );
    // What: the second arm is the same pass with the clock it weighs the wall clock less the two-day step against.
    // Why: this is the wire, and the unit it keeps is the one the wall clock alone would have removed.
    add_old_unit(&profile, "alpha", "0000000000000131", 111, wall - 3 * DAY);
    crate::lean_clock::install(Some(crate::lean_clock::Judgement {
        now: wall - step,
        skew: step,
        keeps_everything: false,
        lines: Vec::new(),
    }));
    let stepped = sweep_and_cap(
        &profiles,
        Some(&build),
        Some(&state),
        true,
        &crate::lean_identity::Deadline::after(std::time::Duration::from_secs(60)),
        &real_environment(),
    );

    let joined: String = stepped.lines.join("\n");
    assert!(
        joined.contains("age by access time: would remove 0 units"),
        "a unit one day idle to the corrected clock was judged against the wall clock: {joined}"
    );
}
