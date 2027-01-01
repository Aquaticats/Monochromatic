//! Controls for the steps' own interface:
//!  a refusal keeps the wrapper's refused status and a Git failure keeps Git's,
//!  and the stop switch's steps are named in the add's order.

use crate::converting_the_main_checkout::subvolume_command::REFUSED_EXIT_CODE;
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_plan::STOP_STEPS;
use crate::extra_working_folders_for_one_project::what_one_zfs_add_asks_the_pool_proves_and_writes_down::add_route_steps_facts_and_refusal::StepRefusal;

#[test]
fn a_refusal_and_a_git_failure_keep_their_statuses() {
    let refused: StepRefusal = StepRefusal::refused(String::from("the slot holds entries"));
    assert_eq!(refused.code, REFUSED_EXIT_CODE);
    assert_eq!(refused.message, "the slot holds entries");
    let failed: StepRefusal = StepRefusal::git(128);
    assert_eq!(failed.code, 128, "Git's own status reaches the person");
    assert!(
        failed.message.is_empty(),
        "a Git failure prints Git's own words"
    );
}

#[test]
fn the_stop_switch_names_the_steps_the_guest_arms_kill_at() {
    for step in [
        "claim",
        "slot-identity",
        "registered",
        "origin-inventory",
        "origin-snapshot-unmount-request",
        "clone",
        "clone-inventory",
        "mount",
        "exchange",
        "filled",
    ] {
        assert!(
            STOP_STEPS.contains(&step),
            "{step} is a step the switch knows"
        );
    }
    let ordered: Vec<&str> = STOP_STEPS.to_vec();
    let at = |step: &str| -> usize {
        return ordered
            .iter()
            .position(|found| return *found == step)
            .expect("the step is named");
    };
    assert!(at("claim") < at("registered"));
    assert!(at("capture-half-written") < at("origin-snapshot-unmount-request"));
    assert!(at("registered") < at("clone"));
    assert!(at("clone") < at("mount"));
    assert!(at("mount") < at("exchange"));
    assert!(at("exchange") < at("filled"));
}

/// What:
///  The fill keeps the snapshot among its inherited places and starts the unmount only after the last read of it.
/// Why:
///  The snapshot answers truly for what it holds even after the live checkout changes,
///  so leaving it out would set a person's file aside as if a writer had written it.
///  Once the writer set-aside has read the snapshot there is no later reader in the fill,
///  so the unmount request starts on its own thread before the restore writes.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(code).toContain('inherited_from.push(snapshot_mount.as_path())');
/// expect(code).not.toContain('the_origin_mount_is_asked_to_go');
/// ```
#[test]
fn the_fill_keeps_the_snapshot_in_its_origins_and_starts_the_unmount_after_the_last_read() {
    let steps: String = include_str!("add_route_steps.rs")
        .lines()
        .map(str::trim_start)
        .filter(|line| return !line.starts_with("//"))
        .collect::<Vec<&str>>()
        .join("\n")
        .split_whitespace()
        .collect();
    assert!(
        steps.contains("inherited_from.push(snapshot_mount.as_path())"),
        "the fill asks the mounted snapshot for what the clone took from it"
    );
    assert!(
        !steps.contains("the_origin_mount_is_asked_to_go"),
        "the fill no longer drops the snapshot from its inherited places"
    );
    assert!(
        steps.contains("prepare_origin_snapshot_unmount("),
        "the fill forms the unmount request it starts after the last read"
    );
    let restore: String = include_str!("add_fill_restore.rs")
        .lines()
        .map(str::trim_start)
        .filter(|line| return !line.starts_with("//"))
        .collect::<Vec<&str>>()
        .join("\n")
        .split_whitespace()
        .collect();
    let read: usize = restore
        .find("set_aside_who_wrote(")
        .expect("the fill reads the snapshot while it sets writers aside");
    let start: usize = restore
        .find("ifletSomestart=start_unmount{start();}")
        .expect("the fill starts the unmount right after the last read");
    let writes: usize = restore
        .find("restore_dirty_carrying(")
        .expect("the restore writes the clone after the unmount starts");
    assert!(
        read < start && start < writes,
        "the unmount starts after the last snapshot read and before the restore writes its first file"
    );
}

/// What:
///  The mount step files the clone's unanswered request before the durable intent,
///  and removes it once the wait is answered.
/// Why:
///  The entry is the trigger a later command reads when the intent's event was lost,
///  so a wait killed before its deadline must leave it behind,
///  and an answered request must leave the repository the one `stat` case
///  again (the design's V15 and its "one file per clone").
///  The step opens the kernel's device,
///  so the order is read from the source,
///  as the clone step's own control reads its report.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(body.indexOf('RecordedWait::publish')).toBeLessThan(body.indexOf('request_the_mount'));
/// ```
#[test]
fn the_mount_step_files_the_request_before_the_intent_and_removes_it_once_answered() {
    let source: &str = include_str!("add_route_steps.rs");
    let code: Vec<&str> = source
        .lines()
        .map(str::trim_start)
        .filter(|line| return !line.starts_with("//"))
        .collect();
    let joined: String = code.join("\n").split_whitespace().collect();
    let step: usize = joined
        .find("pubfnstep_mount(")
        .expect("the mount step is a function of this file");
    let body: &str = &joined[step..];
    let filed: usize = body
        .find("RecordedWait::publish(")
        .expect("the mount step files the clone's request");
    let asked: usize = body
        .find(".request_the_mount(")
        .expect("the mount step asks for the mount");
    let waited: usize = body
        .find("wait_for_the_mount(")
        .expect("the mount step waits for the mount");
    let removed: usize = body
        .find("filed.answered()")
        .expect("the mount step removes the answered request's entry");
    assert!(
        filed < asked,
        "the entry is written with the request and before the intent, so a killed wait leaves the trigger"
    );
    assert!(
        asked < waited && waited < removed,
        "the entry is removed only once the wait is answered"
    );
}

/// What:
///  The mount step checks the slot folder before it writes the request or asks for the mount.
/// Why:
///  An explicit add at a slot a person wrote into after a restart would otherwise mount
///  the clone over those entries (the recovery's own mount path refuses the same).
///  The step opens the kernel's device,
///  so the order is read from the source,
///  as `the_mount_step_files_the_request_before_the_intent_and_removes_it_once_answered` does.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// expect(body.indexOf('refuse_a_slot_that_holds_other_entries')).toBeLessThan(body.indexOf('request_the_mount'));
/// ```
#[test]
fn the_mount_step_refuses_a_slot_holding_other_entries_before_asking_for_the_mount() {
    let source: &str = include_str!("add_route_steps.rs");
    let code: Vec<&str> = source
        .lines()
        .map(str::trim_start)
        .filter(|line| return !line.starts_with("//"))
        .collect();
    let joined: String = code.join("\n").split_whitespace().collect();
    let step: usize = joined
        .find("pubfnstep_mount(")
        .expect("the mount step is a function of this file");
    let body: &str = &joined[step..];
    let checked: usize = body
        .find("refuse_a_slot_that_holds_other_entries(")
        .expect("the mount step checks the slot folder");
    let filed: usize = body
        .find("RecordedWait::publish(")
        .expect("the mount step files the clone's request");
    let asked: usize = body
        .find(".request_the_mount(")
        .expect("the mount step asks for the mount");
    assert!(
        checked < filed && checked < asked,
        "the slot folder is checked before anything asks for the mount"
    );
}
