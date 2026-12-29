//! What:
//!  Read the same sweep records the handler writes,
//!  with a disposable owner.
//! Why:
//!  A released claim leaves a generation,
//!  an expired window leaves its charge,
//!  and a report must neither take a pass nor create the folder that holds one.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! expect(afterRelease).toContain('No live owner');
//! expect(readMark()).toEqual(markBeforeReport);
//! ```

use super::super::pass_budget_file::{
    NAME,
    save_window,
};
use super::super::pass_budget_record::charge;
use super::super::pass_mark::write_the_mark;
use super::super::run_claim::{
    ClaimAnswer,
    take_the_run_claim,
};
use super::super::sweeps_folder::PASS_MARK_NAME;
use super::{
    PassLimit,
    SweepsFolder,
    claim_status,
    sweep_progress,
    window_line,
};
use crate::converting_the_main_checkout::single_owner_claim_record::{
    ClaimPurpose,
    ClaimRecord,
    encode,
};
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::fixture;
use std::fs;
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};
use std::time::Duration;

/// The same one-pass-per-hour example used by the handler's cost controls.
const PASS: Duration = Duration::from_millis(1);
const RULE: PassLimit = PassLimit {
    allowance: PASS,
    period: Duration::from_hours(1),
};

fn folder(name: &str) -> SweepsFolder {
    return SweepsFolder::at(
        fixture(name).join("sweeps"),
        rustix::process::geteuid().as_raw(),
    );
}

#[test]
fn an_absent_directory_stays_absent_and_does_not_choose_the_policy() {
    let folder = folder("no-sweeps-recorded");
    for rule in [None, Some(RULE)] {
        let report = sweep_progress(&folder, rule).join("\n");
        assert!(report.contains("No run claim"), "{report}");
        assert!(
            report.contains(&format!("{PASS_MARK_NAME} is absent")),
            "{report}"
        );
        assert!(report.contains(&format!("No {NAME} window")), "{report}");
        assert_eq!(report.contains("inactive"), rule.is_none(), "{report}");
        assert_eq!(
            report.contains("This build allows"),
            rule.is_some(),
            "{report}"
        );
        assert!(
            !folder
                .directory()
                .try_exists()
                .expect("test the absent directory")
        );
    }
}

#[test]
fn the_latest_claim_can_be_held_or_released_and_the_mark_survives_both() {
    let folder = folder("sweep-claim-and-mark");
    let ClaimAnswer::Held(first) = take_the_run_claim(&folder) else {
        panic!("take the original claim");
    };
    first.release().expect("leave a released generation");
    let ClaimAnswer::Held(current) = take_the_run_claim(&folder) else {
        panic!("take the successor");
    };
    write_the_mark(&folder).expect("a pass is due");
    let mark = folder.pass_mark_path();
    let bytes = fs::read(&mark).expect("the mark");
    let time = fs::symlink_metadata(&mark)
        .expect("mark metadata")
        .modified()
        .expect("modification time");
    let name = current
        .path()
        .file_name()
        .expect("a generation")
        .to_string_lossy()
        .into_owned();
    let live = sweep_progress(&folder, None).join("\n");
    assert!(
        live.contains(&format!("Newest run claim {name}.")),
        "{live}"
    );
    assert!(
        live.contains(&format!("Process {} holds", std::process::id())),
        "{live}"
    );
    assert!(
        live.contains(&format!("{PASS_MARK_NAME} is present. Last modified ")),
        "{live}"
    );
    current.release().expect("release the claim");
    let released = sweep_progress(&folder, None).join("\n");
    assert!(
        released.contains(&format!("Newest run claim {name}.")),
        "{released}"
    );
    assert!(released.contains("No live owner"), "{released}");
    assert_eq!(fs::read(&mark).expect("the mark remains"), bytes);
    assert_eq!(
        fs::symlink_metadata(&mark)
            .expect("the same mark")
            .modified()
            .expect("unchanged time"),
        time
    );
}

#[test]
fn the_same_charge_can_be_below_at_or_beyond_the_limit_or_expired() {
    let folder = folder("budget-detail");
    folder.prepare().expect("a disposable sweep directory");
    let opened = RULE.period;
    let budget = folder.directory().join(NAME);
    let larger = PassLimit {
        allowance: PASS + PASS,
        ..RULE
    };
    for elapsed in [PASS, PASS + PASS] {
        let window = charge(None, opened, elapsed, RULE.period);
        save_window(&folder, &window).expect("the handler's charge");
        let bytes = fs::read(&budget).expect("saved charge");
        let charged = window_line(&folder, Some(RULE), Ok(opened));
        assert!(charged.contains(&window.stamp), "{charged}");
        assert!(
            charged.contains(&format!("{} ms of sweep time", elapsed.as_millis())),
            "{charged}"
        );
        assert!(charged.contains("allowance is spent"), "{charged}");
        let with_room = window_line(&folder, Some(larger), Ok(opened));
        assert_eq!(
            with_room.contains("ms remain"),
            elapsed < larger.allowance,
            "{with_room}"
        );
        let expired = window_line(&folder, Some(RULE), Ok(opened + RULE.period));
        assert!(
            expired.contains("expired") && !expired.contains("events are held"),
            "{expired}"
        );
        let inactive = window_line(&folder, None, Ok(opened));
        assert!(inactive.contains("does not enforce"), "{inactive}");
        let before = window_line(&folder, Some(RULE), Ok(opened.saturating_sub(PASS)));
        assert!(before.contains("unknown"), "{before}");
        let failed = window_line(&folder, Some(RULE), Err(String::from("no boot clock")));
        assert!(failed.contains("no boot clock"), "{failed}");
        assert_eq!(fs::read(&budget).expect("same saved charge"), bytes);
    }
}

#[test]
fn a_swapped_or_writable_directory_is_reported_without_repair() {
    let folder = folder("a-redirected-sweep-directory");
    let target = fixture("the-other-sweep-directory");
    symlink(&target, folder.directory()).expect("a link where the folder goes");
    let redirected = sweep_progress(&folder, Some(RULE)).join("\n");
    assert!(redirected.contains("Sweep records unknown"), "{redirected}");
    assert!(folder.directory().is_symlink());
    assert_eq!(fs::read_dir(&target).expect("the empty target").count(), 0);
    let direct = SweepsFolder::at(target.clone(), rustix::process::geteuid().as_raw());
    let writable = 0o777;
    fs::set_permissions(&target, fs::Permissions::from_mode(writable))
        .expect("a writable directory");
    let refused = sweep_progress(&direct, None).join("\n");
    assert!(refused.contains("Sweep records unknown"), "{refused}");
    assert_eq!(
        fs::metadata(&target)
            .expect("unchanged mode")
            .permissions()
            .mode()
            & 0o7777,
        writable
    );
}

#[test]
fn a_claim_from_another_pid_namespace_distinguishes_an_age_hold_from_a_live_process() {
    let folder = folder("sweep-held-on-age");
    let ClaimAnswer::Held(claim) = take_the_run_claim(&folder) else {
        panic!("take the claim");
    };
    let path = claim.path().to_owned();
    claim.release().expect("release the original claim");
    let pid = i64::from(std::process::id());
    let contents = encode(&ClaimRecord::Owned {
        pid,
        birth: String::from("unused in another namespace"),
        namespace: Some(String::from("pid:[not-this-namespace]")),
        forced_act_since: None,
        purpose: ClaimPurpose::AnythingElse,
    });
    fs::write(&path, &contents).expect("a fresh claim in another namespace");
    let fresh = sweep_progress(&folder, None).join("\n");
    assert!(fresh.contains("another PID namespace"), "{fresh}");
    assert!(fresh.contains("by age"), "{fresh}");
    assert!(fresh.contains(&pid.to_string()), "{fresh}");
    assert!(!fresh.contains("holds this claim"), "{fresh}");
    let file = fs::File::open(&path).expect("hold the claim");
    file.set_modified(std::time::SystemTime::now() + RULE.period)
        .expect("a time ahead of the reading clock");
    let ahead = sweep_progress(&folder, None).join("\n");
    assert!(ahead.contains("owner is unknown"), "{ahead}");
    assert!(ahead.contains("another PID namespace"), "{ahead}");
    assert!(ahead.contains("ahead"), "{ahead}");
    assert!(ahead.contains("Leave the claim in place"), "{ahead}");
    assert!(!ahead.contains("rm --"), "{ahead}");
    assert_eq!(fs::read_to_string(path).expect("unchanged claim"), contents);
}

#[test]
fn a_bad_claim_and_a_link_in_place_of_a_budget_leave_the_mark_visible() {
    let folder = folder("unreadable-sweep-records");
    let ClaimAnswer::Held(claim) = take_the_run_claim(&folder) else {
        panic!("take the claim");
    };
    let path = claim.path().to_owned();
    claim.release().expect("release the claim");
    fs::write(&path, b"unreadable record").expect("a malformed released claim");
    let mark = folder.pass_mark_path();
    let budget = folder.directory().join(NAME);
    write_the_mark(&folder).expect("a duplicate event");
    symlink(&mark, &budget).expect("the budget is a link");
    let report = sweep_progress(&folder, Some(RULE)).join("\n");
    assert!(report.contains("owner is unknown"), "{report}");
    assert!(report.contains(path.to_string_lossy().as_ref()), "{report}");
    assert!(report.contains("Leave the claim in place"), "{report}");
    assert!(!report.contains("remove it"), "{report}");
    assert!(!report.contains("rm --"), "{report}");
    assert!(
        report.contains(&format!("{NAME} window is unknown")),
        "{report}"
    );
    assert!(
        report.contains(&format!("{PASS_MARK_NAME} is present")),
        "{report}"
    );
    assert!(budget.is_symlink());
    assert_eq!(
        fs::read(&path).expect("claim unchanged"),
        b"unreadable record"
    );
    fs::set_permissions(&path, fs::Permissions::from_mode(0o644))
        .expect("a claim with public read bits");
    assert!(
        claim_status(&path, rustix::process::geteuid().as_raw())
            .expect_err("a claim cannot be public")
            .contains("mode")
    );
}
