//! The tests of which containers Podman made go after they ended,
//! and which stay.

use std::{
    collections::HashSet,
    os::unix::fs::PermissionsExt,
    time::Duration,
};

use crate::lean::podman_cleanup::{
    Container,
    ContainerNow,
    KeepCause,
    PodmanOutcome,
    clean_podman,
    summary_lines,
};
use crate::lean::podman_real::RealPodman;
use crate::lean::test_support::scratch;
use crate::lean::test_support::{
    DAY,
    NOW,
};
use monochromatic_old_leftover_removal::deadline::Deadline;
use monochromatic_old_leftover_removal::time_stamps::format_iso_millis;

/// The Podman stand-in and rows of the cleanup's other tests.
use super::podman_cleanup_tests::{
    Fake,
    image,
    spare_time,
    working_container,
};

/// The grace period of these tests.
const GRACE: i64 = 7 * DAY;

/// A container Podman made that ran for a minute and ended `ago` seconds ago.
fn ended(
    id: &str,
    image_id: &str,
    ago: i64,
) -> Container {
    return Container {
        id: id.to_string(),
        image_id: image_id.to_string(),
        created: NOW - 40 * DAY,
        state: String::from("exited"),
        command: vec![String::from("sh")],
        name: format!("name-of-{id}"),
        image_name: String::from("localhost/probe:old"),
        started: NOW - ago - 60,
        finished: NOW - ago,
        end_recorded: true,
        infra: false,
    };
}

/// A pass over this Podman and the lines it printed.
fn a_pass(
    fake: &Fake,
    dry_run: bool,
) -> (PodmanOutcome, Vec<String>) {
    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman(
        fake,
        &HashSet::new(),
        GRACE,
        NOW,
        dry_run,
        &spare_time(),
        &mut log,
    );
    return (outcome, log);
}

/// A Podman with no image and these containers.
fn with_containers(containers: Vec<Container>) -> Fake {
    let mut fake: Fake = Fake::with_images(Vec::new());
    fake.containers = containers;
    return fake;
}

/// The reason one container stayed.
fn cause_of(
    outcome: &PodmanOutcome,
    id: &str,
) -> KeepCause {
    return outcome
        .kept_stopped
        .iter()
        .find(|(kept, _, _)| return kept == id)
        .expect("the container is kept")
        .1;
}

#[test]
fn a_container_goes_once_its_end_not_its_making_is_older_than_the_grace_period() {
    let mut stopped: Container = ended("stopped-old", "img", GRACE + 1);
    stopped.state = String::from("stopped");
    let fake: Fake = with_containers(vec![
        ended("old", "img", GRACE + 1),
        // Made forty days ago, as every row here, and ended within the grace period.
        ended("at-grace", "img", GRACE),
        stopped,
    ]);
    let (outcome, _) = a_pass(&fake, false);
    assert_eq!(
        *fake.removed_stopped.borrow(),
        vec![String::from("old"), String::from("stopped-old")],
        "{outcome:?}"
    );
    assert_eq!(cause_of(&outcome, "at-grace"), KeepCause::WithinGrace);
    assert!(fake.removed_containers.borrow().is_empty());
}

#[test]
fn only_a_container_that_ran_and_ended_is_touched() {
    let cases: [(&str, KeepCause); 8] = [
        ("running", KeepCause::InUse),
        ("paused", KeepCause::InUse),
        ("stopping", KeepCause::InUse),
        ("removing", KeepCause::InUse),
        ("created", KeepCause::NeverStarted),
        ("initialized", KeepCause::NeverStarted),
        ("unknown", KeepCause::UnknownState),
        ("restarting", KeepCause::UnknownState),
    ];
    let mut containers: Vec<Container> = Vec::new();
    for (state, _) in cases {
        let mut row: Container = ended(state, "img", 30 * DAY);
        row.state = state.to_string();
        containers.push(row);
    }
    let fake: Fake = with_containers(containers);
    let (outcome, _) = a_pass(&fake, false);
    assert!(fake.removed_stopped.borrow().is_empty(), "{outcome:?}");
    for (state, cause) in cases {
        assert_eq!(cause_of(&outcome, state), cause, "{state}");
    }
}

#[test]
fn a_pods_infra_container_is_not_asked_for() {
    let mut infra: Container = ended("infra", "img", 30 * DAY);
    infra.infra = true;
    let fake: Fake = with_containers(vec![infra]);
    let (outcome, _) = a_pass(&fake, false);
    assert!(fake.removed_stopped.borrow().is_empty(), "{outcome:?}");
    assert_eq!(cause_of(&outcome, "infra"), KeepCause::PodInfra);
}

#[test]
fn an_end_that_cannot_be_read_keeps_the_container_and_is_said_once() {
    // A start after the recorded end clears `Exited` and leaves the earlier end.
    let mut started_again: Container = ended("started-again", "img", 30 * DAY);
    started_again.end_recorded = false;
    let mut no_time: Container = ended("no-time", "img", 30 * DAY);
    no_time.finished = -62_135_596_800;
    let fake: Fake = with_containers(vec![started_again, no_time]);
    let (outcome, log) = a_pass(&fake, false);
    assert!(fake.removed_stopped.borrow().is_empty(), "{outcome:?}");
    assert_eq!(cause_of(&outcome, "started-again"), KeepCause::EndUnread);
    assert_eq!(cause_of(&outcome, "no-time"), KeepCause::EndUnread);
    assert_eq!(
        log,
        vec![String::from(
            "keeping stopped containers whose end cannot be read, because Podman records no end of their last run: started-again, no-time"
        )]
    );
}

#[test]
fn a_container_that_changed_since_the_listing_stays() {
    let listed: Container = ended("moved", "img", 30 * DAY);
    let same: ContainerNow = ContainerNow {
        state: listed.state.clone(),
        started: listed.started,
        finished: listed.finished,
    };
    let answers: [Result<ContainerNow, String>; 4] = [
        Ok(ContainerNow {
            state: String::from("running"),
            ..same.clone()
        }),
        Ok(ContainerNow {
            started: NOW - 60,
            ..same.clone()
        }),
        Ok(ContainerNow {
            finished: NOW - 60,
            ..same.clone()
        }),
        Err(String::from("no answer")),
    ];
    for answer in answers {
        let mut fake: Fake = with_containers(vec![listed.clone()]);
        fake.now_of.insert(String::from("moved"), answer.clone());
        let (outcome, _) = a_pass(&fake, false);
        assert!(fake.removed_stopped.borrow().is_empty(), "{answer:?}");
        assert_eq!(cause_of(&outcome, "moved"), KeepCause::ChangedOrUnanswered);
    }
}

#[test]
fn an_image_is_judged_as_free_in_the_pass_that_removes_its_container() {
    let images = vec![image("held", "<none>", "<none>", 30 * DAY)];
    for dry_run in [false, true] {
        let mut fake: Fake = Fake::with_images(images.clone());
        fake.containers = vec![ended("old", "held", 30 * DAY)];
        let (outcome, _) = a_pass(&fake, dry_run);
        assert_eq!(outcome.images, vec![String::from("held")], "{outcome:?}");
    }
}

#[test]
fn a_dry_run_names_the_container_and_removes_nothing() {
    let fake: Fake = with_containers(vec![ended("old", "4c52306c327b", 8 * DAY)]);
    let (outcome, log) = a_pass(&fake, true);
    assert_eq!(outcome.stopped, vec![String::from("old")]);
    assert!(fake.removed_stopped.borrow().is_empty());
    let end: String = format_iso_millis((NOW - 8 * DAY) * 1_000);
    assert_eq!(
        log,
        vec![format!(
            "would remove stopped container old: name name-of-old, image localhost/probe:old (4c52306c327b), ended {end}, its own files 3.00 GiB (3221225472 bytes), longer than {GRACE} s ago"
        )]
    );
}

#[test]
fn a_refused_removal_keeps_the_container_and_its_image() {
    let refusals: [(&str, usize); 3] = [
        (
            "cannot remove container old as it is running - running or paused containers cannot be removed without force: container state improper",
            0,
        ),
        (
            "container old has dependent containers which must be removed before it: abc: container already exists",
            0,
        ),
        ("something else", 1),
    ];
    for (refusal, failures) in refusals {
        let mut fake: Fake = Fake::with_images(vec![image("held", "<none>", "<none>", 30 * DAY)]);
        fake.containers = vec![ended("old", "held", 30 * DAY)];
        fake.container_refusals
            .insert(String::from("old"), refusal.to_string());
        let (outcome, _) = a_pass(&fake, false);
        assert!(outcome.stopped.is_empty(), "{outcome:?}");
        assert!(outcome.images.is_empty(), "{outcome:?}");
        assert_eq!(cause_of(&outcome, "old"), KeepCause::Refused);
        assert_eq!(outcome.failures.len(), failures, "{refusal}");
    }
}

#[test]
fn no_removal_starts_after_the_deadline() {
    let fake: Fake = with_containers(vec![ended("old", "img", 30 * DAY)]);
    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman(
        &fake,
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &Deadline::after(Duration::ZERO),
        &mut log,
    );
    assert!(fake.removed_stopped.borrow().is_empty(), "{outcome:?}");
    assert_eq!(cause_of(&outcome, "old"), KeepCause::Deadline);
    assert!(outcome.cut, "{outcome:?}");
}

#[test]
fn the_summary_counts_the_other_containers_by_reason() {
    let mut running: Container = ended("runs", "img", 30 * DAY);
    running.state = String::from("running");
    let fake: Fake = with_containers(vec![
        ended("old", "img", 30 * DAY),
        ended("young", "img", DAY),
        running,
        working_container("young-work", "img", 60),
    ]);
    let (outcome, _) = a_pass(&fake, false);
    let lines: Vec<String> = summary_lines(&outcome, false);
    assert!(
        lines[0].contains("removed 0 images, 0 working containers, 1 stopped containers"),
        "{lines:#?}"
    );
    assert!(
        lines.iter().any(|line| {
            return line
                == "  other containers kept by reason: 1 running, paused, stopping or being removed; 1 within the grace period";
        }),
        "{lines:#?}"
    );
}

/// One row of a stand-in's container listing.
fn listed_row(
    id: &str,
    start: i64,
    end: i64,
    recorded: bool,
    infra: bool,
) -> String {
    return format!(
        "{{\"Id\":\"{id}\",\"ImageID\":\"4c52306c327bffff\",\"Image\":\"localhost/probe:old\",\"Names\":[\"probe\"],\"Created\":1,\"State\":\"exited\",\"Command\":[\"sh\"],\"StartedAt\":{start},\"ExitedAt\":{end},\"Exited\":{recorded},\"IsInfra\":{infra}}}"
    );
}

/// The real reader against a stand-in `podman`:
/// the listing's fields are read,
/// the two questions are asked,
/// and the removal is a plain `rm`.
#[test]
fn the_real_reader_asks_again_and_removes_without_force() {
    let root = scratch();
    let program: std::path::PathBuf = root.path().join("podman");
    let calls: std::path::PathBuf = root.path().join("calls.log");
    let end: i64 = NOW - 30 * DAY;
    let start: i64 = end - 60;
    // One row that goes, one whose end Podman did not record, and one infra container of a pod.
    let listing: String = format!(
        "[{},{},{}]",
        listed_row("old", start, end, true, false),
        listed_row("unrecorded", start, end, false, false),
        listed_row("infra", start, end, true, true),
    );
    std::fs::write(
        &program,
        format!(
            "#!/bin/sh\n\
             printf '%s\\n' \"$*\" >> \"{calls}\"\n\
             case \"$*\" in\n\
             'images '*|'volume '*) printf '%s\\n' '[]' ;;\n\
             'ps '*) printf '%s\\n' '{listing}' ;;\n\
             'container inspect --size '*) printf '%s\\n' 4096 ;;\n\
             'container inspect '*) printf '%s\\n' 'exited {start} {end}' ;;\n\
             'rm old') : ;;\n\
             *) exit 99 ;;\n\
             esac\n",
            calls = calls.display(),
        ),
    )
    .expect("writes the stand-in");
    std::fs::set_permissions(&program, std::fs::Permissions::from_mode(0o755))
        .expect("makes the stand-in runnable");
    let mut log: Vec<String> = Vec::new();
    let outcome: PodmanOutcome = clean_podman(
        &RealPodman::running(&program),
        &HashSet::new(),
        GRACE,
        NOW,
        false,
        &spare_time(),
        &mut log,
    );
    assert_eq!(
        outcome.stopped,
        vec![String::from("old")],
        "{outcome:?} {log:?}"
    );
    assert!(outcome.failures.is_empty(), "{outcome:?}");
    assert_eq!(cause_of(&outcome, "unrecorded"), KeepCause::EndUnread);
    assert_eq!(cause_of(&outcome, "infra"), KeepCause::PodInfra);
    assert!(
        log.iter().any(|line| {
            return line.starts_with("removing stopped container old:")
                && line.contains("name probe, image localhost/probe:old (4c52306c327b)")
                && line.contains("(4096 bytes)");
        }),
        "{log:?}"
    );
    let asked: String = std::fs::read_to_string(&calls).expect("reads the calls");
    let about_it: Vec<&str> = asked
        .lines()
        .filter(|line| return line.starts_with("container ") || line.starts_with("rm "))
        .collect();
    assert_eq!(
        about_it,
        vec![
            "container inspect --size --format {{json .SizeRw}} old",
            "container inspect --format {{.State.Status}} {{.State.StartedAt.Unix}} {{.State.FinishedAt.Unix}} old",
            "rm old",
        ]
    );
}
