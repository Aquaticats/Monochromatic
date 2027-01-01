//! What:
//!  Controls for the stop a standing removal plan leaves the add,
//!  one for every state the plan's head word and the pool's answer make.
//! Why:
//!  A person who meets a standing plan must read the one command that ends it,
//!  so each state's sentence is asserted by the command words that state's facts give,
//!  and the cancel command is asserted beside it only where the plan records nothing destroyed
//!  (`doc/decision/cli-git-zfs-step-10-reach-plan-text-grants-and-migration-timing.md`,
//!  choice 2C;
//!  `doc/planning/cli-git-zfs-add-binding-record-design.md`,
//!  `V24`).
//!  The pool is scripted because no control on a person's machine may open `/dev/zfs`,
//!  and the plan is a fixture file under the clone's own GUID,
//!  which is the name the plan's grammar gives it.
//!
//! In TS you'd write (pseudocode):
//! ```ts
//! const stop = refuseWhileAPlanStands(route, probe); // throws with the command for this state
//! ```

use super::refuse_while_a_plan_stands;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::a_planted_plans_snapshot_line::a_line_of;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::the_destruction_plan_a_control_plants::{
    ACloneAPlanNames,
    APlanAControlPlants,
    plant,
};
use crate::making_and_mounting_a_worktree_clone::making_a_clone_of_a_worktree_with_zfs::add_route_gate::RouteFacts;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::plan_folder_read::PLAN_HEADER;
use crate::making_and_mounting_a_worktree_clone::the_record_and_the_lock_the_zfs_clone_route_keeps::registration_home::plans_folder;
use crate::the_parts_that_run_as_root_and_the_scans_they_make::the_root_modes_that_attach_and_unmount_zfs_clones::sweep_dataset_reader::DatasetReader;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::settling_the_records_of_a_zfs_clone::settling_fixtures::{
    ScriptedProbe,
    a_guid,
    an_identity,
};
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_record::PlanAttempt;
use crate::removing_a_worktree_clone_and_settling_what_it_leaves::proving_a_zfs_clone_may_be_removed::plan_words::{
    HeadWord,
    SnapshotOutcome,
};
use std::path::PathBuf;

/// The slot every fixture add fills.
const SLOT: &str = "topic";

/// The container the fixture clone is made in.
const CONTAINER: &str = "tank/worktree-clones";

/// The clone the fixture add would make,
/// which is the container's child named by the slot.
const CLONE: &str = "tank/worktree-clones/topic";

/// The GUID the fixture plan records for that clone.
const CLONE_GUID: u64 = 4_821_193_048_571_903_102;

/// The plan's first attempt line,
/// which is the line a plan's first write records for one snapshot,
/// and the only line a plan that witnesses nothing destroyed holds.
const A_PLANS_FIRST_WRITE: &[(u64, SnapshotOutcome)] = &[(0, SnapshotOutcome::Planned)];

/// One snapshot's history where the removal planned it and then proved it gone,
/// which is what a plan that witnesses a destroy holds.
const PLANNED_AND_THEN_DESTROYED: &[(u64, SnapshotOutcome)] = &[
    (0, SnapshotOutcome::Planned),
    (1, SnapshotOutcome::Destroyed),
];

/// The words the settling command's line always carries.
const THE_SETTLING_WORDS: &str = "settle-worktree-clone-record";

/// The words the removal's line always carries.
const THE_REMOVAL_WORDS: &str = "resumes from the plan and ends it";

/// The words the finish pass's wait line always carries.
const THE_WAIT_WORDS: &str = "wait: the pool cannot prove the clone's absence";

/// The words the cancel command's clause carries.
const THE_CANCEL_WORDS: &str = "cancel-worktree-removal";

/// One add's route,
/// with a fixture's common directory and no plan in it.
///
/// Why no plan folder:
///  a repository that never saw a removal has none,
///  and the removal's own writer makes it `0700` when it publishes the first plan.
fn a_route(name: &str) -> RouteFacts {
    let root: PathBuf = monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture(name);
    let common: PathBuf = root.join(".git");
    std::fs::create_dir_all(common.as_path()).expect("the common directory");
    return RouteFacts {
        source_root: root.clone(),
        common_dir: common,
        git_dir: root.join(".git"),
        destination: root.join(".claude").join("worktrees").join(SLOT),
        slot: String::from(SLOT),
        checkout_dataset: String::from("tank/checkouts/checkout"),
        container_dataset: String::from(CONTAINER),
        pool: String::from("tank"),
    };
}

/// The clone a fixture add would make,
/// in one route's own common directory.
fn this_adds_clone(route: &RouteFacts) -> ACloneAPlanNames {
    return ACloneAPlanNames::a_fixture_clone(
        route.common_dir.as_path(),
        CLONE,
        a_guid(CLONE_GUID),
    );
}

/// The plan one snapshot's history makes of this add's clone,
/// with the head word the control names,
/// published by the removal's own writer.
fn write_plan(
    route: &RouteFacts,
    head: HeadWord,
    history: &[(u64, SnapshotOutcome)],
) -> PathBuf {
    let first_write: APlanAControlPlants =
        APlanAControlPlants::a_removals_first_write(this_adds_clone(route));
    let attempts: Vec<PlanAttempt> = history
        .iter()
        .map(|(attempt, outcome)| return a_line_of(&first_write, *attempt, *outcome))
        .collect();
    let mut plan: APlanAControlPlants = first_write;
    plan.attempts = attempts;
    plan.head = head;
    return plant(&plan);
}

/// One add's route with a plan naming this add's clone already written.
fn a_route_with_a_plan(
    name: &str,
    head: HeadWord,
    history: &[(u64, SnapshotOutcome)],
) -> RouteFacts {
    let route: RouteFacts = a_route(name);
    write_plan(&route, head, history);
    return route;
}

/// The sentence the add stops with,
/// which a control reads instead of the add's exit status.
fn the_stop(
    route: &RouteFacts,
    probe: &dyn DatasetReader,
) -> String {
    return match refuse_while_a_plan_stands(route, probe) {
        Ok(()) => panic!("the fixture's plan names this add's clone, so the add stops"),
        Err(refusal) => refusal.message,
    };
}

/// A pool whose clone answers under its own name,
/// which is the state every live clone is in.
fn the_clone_stands() -> ScriptedProbe {
    return ScriptedProbe::answering(vec![(CLONE, an_identity(CLONE_GUID, 7))]);
}

/// A pool proving the absence,
/// which is what a container without the clone answers.
fn the_clone_is_proved_gone() -> ScriptedProbe {
    return ScriptedProbe::empty().listing_children(&[&format!("{CONTAINER}/other")]);
}

/// A pool that could not prove the absence,
/// which is what a refused listing answers.
fn the_absence_is_unproved() -> ScriptedProbe {
    return ScriptedProbe::empty().refusing_the_listing("the pool answered EIO");
}

/// The five head words a plan's grammar allows,
/// which every state control walks.
const EVERY_HEAD_WORD: &[HeadWord] = &[
    HeadWord::Present,
    HeadWord::Requested,
    HeadWord::Gone,
    HeadWord::Refused,
    HeadWord::Unknown,
];

/// A clone that stands is the removal's state whatever the plan's head word says,
/// because the plan's clone is the same clone however the demand was recorded.
#[test]
fn a_clone_that_stands_names_the_removal_for_every_head_word() {
    for &head in EVERY_HEAD_WORD {
        let route: RouteFacts = a_route_with_a_plan(
            format!("stop-stands-{}", head.word()).as_str(),
            head,
            A_PLANS_FIRST_WRITE,
        );
        let sentence: String = the_stop(&route, &the_clone_stands());
        assert!(
            sentence.contains(THE_REMOVAL_WORDS),
            "a clone that stands names the removal beside head `{}`: {sentence}",
            head.word()
        );
        assert!(
            !sentence.contains(THE_SETTLING_WORDS),
            "and never the settling command: {sentence}"
        );
    }
}

/// A proved absence names the settling command where the plan's head still stands,
/// and the removal where the head was already gone.
#[test]
fn a_proved_absence_names_the_command_the_head_word_gives() {
    for &head in EVERY_HEAD_WORD {
        let route: RouteFacts = a_route_with_a_plan(
            format!("stop-gone-{}", head.word()).as_str(),
            head,
            A_PLANS_FIRST_WRITE,
        );
        let sentence: String = the_stop(&route, &the_clone_is_proved_gone());
        let settling: bool = matches!(head, HeadWord::Present | HeadWord::Refused);
        assert_eq!(
            sentence.contains(THE_SETTLING_WORDS),
            settling,
            "head `{}` names the settling command only where the head still stands: {sentence}",
            head.word()
        );
        assert_eq!(
            sentence.contains(THE_REMOVAL_WORDS),
            !settling,
            "and the removal for the other three words: {sentence}"
        );
    }
}

/// An absence the pool could not prove names the settling command for every head word but `gone`,
/// whose route is the finish pass and which names no command to run.
#[test]
fn an_unproved_absence_names_the_settling_command_unless_the_head_is_gone() {
    for &head in EVERY_HEAD_WORD {
        let route: RouteFacts = a_route_with_a_plan(
            format!("stop-unproved-{}", head.word()).as_str(),
            head,
            A_PLANS_FIRST_WRITE,
        );
        let sentence: String = the_stop(&route, &the_absence_is_unproved());
        if head == HeadWord::Gone {
            assert!(
                sentence.contains(THE_WAIT_WORDS),
                "a `gone` head the pool cannot prove is the finish pass's wait line: {sentence}"
            );
            assert!(
                !sentence.contains(THE_SETTLING_WORDS) && !sentence.contains(THE_REMOVAL_WORDS),
                "and names no command to run: {sentence}"
            );
            continue;
        }
        assert!(
            sentence.contains(THE_SETTLING_WORDS),
            "head `{}` with an unproved absence names the settling command: {sentence}",
            head.word()
        );
        assert!(
            sentence.contains("the pool answered EIO"),
            "and the pool's own words are the evidence: {sentence}"
        );
    }
}

/// A recorded name that answers another clone is the state no command settles,
/// so the sentence names the records a person reads and no command.
#[test]
fn a_reused_name_names_the_records_and_no_command() {
    let route: RouteFacts =
        a_route_with_a_plan("stop-reused", HeadWord::Present, A_PLANS_FIRST_WRITE);
    let probe: ScriptedProbe =
        ScriptedProbe::answering(vec![(CLONE, an_identity(CLONE_GUID + 1, 7))]);
    let sentence: String = the_stop(&route, &probe);
    assert!(
        sentence.contains("no command of this release settles the state"),
        "{sentence}"
    );
    assert!(
        sentence.contains("doctor"),
        "the reader's next step is named: {sentence}"
    );
    assert!(
        sentence.contains(&(CLONE_GUID + 1).to_string()),
        "the GUID that took the name is named: {sentence}"
    );
    for command in [THE_SETTLING_WORDS, THE_REMOVAL_WORDS, THE_WAIT_WORDS] {
        assert!(
            !sentence.contains(command),
            "no command is named beside a reused name (`{command}`): {sentence}"
        );
    }
    assert!(
        !sentence.contains(THE_CANCEL_WORDS),
        "and no clause says a worktree the name does not hold can be kept: {sentence}"
    );
}

/// A plan whose every attempt line still says `planned` and whose head left the
/// clone standing is the one state that names the cancel command too.
#[test]
fn a_plan_witnessing_no_destroy_names_the_cancel_command() {
    for head in [HeadWord::Present, HeadWord::Refused] {
        let route: RouteFacts = a_route_with_a_plan(
            format!("stop-cancel-{}", head.word()).as_str(),
            head,
            A_PLANS_FIRST_WRITE,
        );
        let sentence: String = the_stop(&route, &the_clone_is_proved_gone());
        assert!(
            sentence.contains(THE_CANCEL_WORDS),
            "head `{}` over planned attempts names the cancel command: {sentence}",
            head.word()
        );
        assert!(
            sentence.contains(SLOT),
            "the cancel command names the slot: {sentence}"
        );
        assert!(
            !sentence.contains("no management grammar admits it"),
            "and no longer claims no grammar admits the command, because one does: {sentence}"
        );
        assert!(
            sentence.contains("reports that and restores nothing"),
            "and says what the command does with what the plan holds: {sentence}"
        );
    }
}

/// A plan holding one attempt that left `planned` witnesses a destroy,
/// so the cancel command is not named,
/// and neither is it beside a head word that gave up the clone or could not be attributed.
#[test]
fn a_plan_witnessing_a_destroy_names_no_cancel_command() {
    let destroyed: RouteFacts = a_route_with_a_plan(
        "stop-cancel-destroyed",
        HeadWord::Present,
        PLANNED_AND_THEN_DESTROYED,
    );
    let sentence: String = the_stop(&destroyed, &the_clone_is_proved_gone());
    assert!(
        !sentence.contains(THE_CANCEL_WORDS),
        "an attempt past `planned` names no cancel command: {sentence}"
    );
    for head in [HeadWord::Requested, HeadWord::Gone, HeadWord::Unknown] {
        let route: RouteFacts = a_route_with_a_plan(
            format!("stop-cancel-head-{}", head.word()).as_str(),
            head,
            A_PLANS_FIRST_WRITE,
        );
        let words: String = the_stop(&route, &the_clone_stands());
        assert!(
            !words.contains(THE_CANCEL_WORDS),
            "head `{}` names no cancel command: {words}",
            head.word()
        );
    }
}

/// A plan this add cannot read keeps the refusal it always gave,
/// which names no command at all,
/// because nothing about such a plan is proved.
#[test]
fn a_plan_the_add_cannot_read_names_no_command() {
    let route: RouteFacts =
        a_route_with_a_plan("stop-unreadable", HeadWord::Present, A_PLANS_FIRST_WRITE);
    let plan: PathBuf =
        plans_folder(route.common_dir.as_path()).join(a_guid(CLONE_GUID).file_name());
    std::fs::write(
        plan.as_path(),
        format!("{PLAN_HEADER}\ncloneDataset={CLONE}\ncloneGuid={CLONE_GUID}\n").as_bytes(),
    )
    .expect("the plan without a head line");
    let sentence: String = the_stop(&route, &the_clone_stands());
    assert!(
        sentence.contains("was not read as a plan"),
        "the refusal names what the plan failed to say: {sentence}"
    );
    assert!(
        sentence.contains("head="),
        "and names the field it could not read: {sentence}"
    );
    for command in [
        THE_SETTLING_WORDS,
        THE_REMOVAL_WORDS,
        THE_CANCEL_WORDS,
        THE_WAIT_WORDS,
    ] {
        assert!(
            !sentence.contains(command),
            "an unread plan names no command (`{command}`): {sentence}"
        );
    }
}

/// A head word outside the plan design's five is a plan this add cannot read,
/// which is the same refusal rather than a guess at the command.
#[test]
fn a_head_word_outside_the_five_refuses_the_plan() {
    let route: RouteFacts =
        a_route_with_a_plan("stop-head-word", HeadWord::Present, A_PLANS_FIRST_WRITE);
    let plan: PathBuf =
        plans_folder(route.common_dir.as_path()).join(a_guid(CLONE_GUID).file_name());
    let grammatical: String =
        std::fs::read_to_string(plan.as_path()).expect("the planted plan reads");
    std::fs::write(
        plan.as_path(),
        grammatical
            .replacen("head=present", "head=finished", 1)
            .as_bytes(),
    )
    .expect("the plan with a head word outside the five");
    let sentence: String = the_stop(&route, &the_clone_stands());
    assert!(sentence.contains("was not read as a plan"), "{sentence}");
    assert!(
        sentence.contains("`finished`"),
        "the word the plan holds is named: {sentence}"
    );
}

/// A folder holding no plan naming this clone lets the add go on,
/// which is every add that meets no removal.
#[test]
fn a_folder_with_no_plan_for_this_clone_lets_the_add_go_on() {
    let empty: RouteFacts = a_route("stop-no-plan");
    assert!(
        refuse_while_a_plan_stands(&empty, &the_clone_stands()).is_ok(),
        "no plan naming the clone stops nothing"
    );
    let other: RouteFacts = a_route("stop-other-plan");
    let another_clone: APlanAControlPlants =
        APlanAControlPlants::a_removals_first_write(ACloneAPlanNames::a_fixture_clone(
            other.common_dir.as_path(),
            "tank/worktree-clones/other",
            a_guid(CLONE_GUID + 1),
        ));
    plant(&another_clone);
    assert!(
        refuse_while_a_plan_stands(&other, &the_clone_stands()).is_ok(),
        "another clone's plan stops nothing"
    );
}

/// An owed plan at this clone's name does not stop a new add of the slot.
/// Why:
///  The old clone stays until its last mount copy ends,
/// so a new worktree of the same name must be a clone again under a dataset name of its own.
#[test]
fn an_owed_plan_at_this_clones_name_lets_the_add_go_on() {
    let route: RouteFacts = a_route_with_a_plan("stop-owed", HeadWord::Owed, A_PLANS_FIRST_WRITE);
    assert!(
        refuse_while_a_plan_stands(&route, &the_clone_stands()).is_ok(),
        "an owed plan of the same slot lets the new add go on"
    );
}

/// The sentence names the plan,
/// the head word,
/// the GUID and the pool's answer,
/// so a person can tell two standing plans apart.
#[test]
fn the_sentence_names_the_plan_the_head_and_the_pool_answer() {
    let route: RouteFacts =
        a_route_with_a_plan("stop-sentence", HeadWord::Requested, A_PLANS_FIRST_WRITE);
    let sentence: String = the_stop(&route, &the_clone_is_proved_gone());
    let plan: PathBuf =
        plans_folder(route.common_dir.as_path()).join(a_guid(CLONE_GUID).file_name());
    assert!(
        sentence.contains(plan.display().to_string().as_str()),
        "the plan's own path is named: {sentence}"
    );
    assert!(
        sentence.contains("`requested`"),
        "the head word is named: {sentence}"
    );
    assert!(
        sentence.contains(CLONE_GUID.to_string().as_str()),
        "the plan's clone GUID is named: {sentence}"
    );
    assert!(
        sentence.contains("no child of the clone container carries that GUID"),
        "the pool's answer is named: {sentence}"
    );
}
