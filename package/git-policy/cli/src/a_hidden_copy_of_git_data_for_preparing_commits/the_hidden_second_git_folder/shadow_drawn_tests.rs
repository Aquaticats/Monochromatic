//! Controls for the shadows the service draws out of the pool ahead of a commit:
//!  a draw hands out what a creation makes and is taken out of the pool,
//!  an empty pool answers nothing,
//!  a member that is not what a creation would make is refused and the next one is drawn,
//!  a tree nothing renewed is swept while a held one is left,
//!  a removal of a worktree leaves the tree a commit holds and takes the one nobody renewed,
//!  and a held tree is renewed until it is released.

use super::*;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_drawn_nothing_holds::nothing_holds;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_drawn_renewal_reading::{
    nothing_holds_after,
    renewed_at,
};
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_names_states_lease_and_verdicts_of_a_queued_work_item::claim_time::ClaimTime;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::capture_invocation::{
    InvocationCapture,
    capture_invocation_base,
    capture_invocation_layout,
};
use crate::reading_what_a_commit_would_save::building_the_private_index_keeping_the_timing_figures_and_making_the_message::commit_build_part_durations::BuildPartClock;
/// The one rename that publishes a reading whole,
/// which a control writes a renewal reading through.
use crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::private_storage_replacing_a_record::replace_private_file_unsynced;
use crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::the_protocol_lines_and_the_sentence_of_each_failure::service_protocol_encode_service_messages::encode_service;
/// The stand-in service of one control,
/// and the protocol lines it answers.
use crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::ServiceMessage;
/// The stock the service keeps its drawn trees in,
/// which a control asks exactly as the service's answer does.
use crate::the_background_commit_helper::what_the_commit_service_keeps_while_it_lands_and_what_it_leaves_when_it_ends::service_shadow_draw::DrawnShadows;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_for_one_commit::may_be_handed_a_tree;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_template::ShadowTemplate;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_create_the_commit_free_parts::create_shadow_template;
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool::{
    fill,
    members,
    pool_root,
};
use crate::a_hidden_copy_of_git_data_for_preparing_commits::the_hidden_second_git_folder::shadow_pool_member::refusal;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use crate::waits_logs_names_and_checksums_used_everywhere::the_hooks_off_arguments_and_the_request_and_reply_of_one_git_run::transaction_git_request_and_reply_types::GitContext;
use std::io::{
    BufRead,
    BufReader,
    Write,
};
use std::os::unix::net::UnixListener;
use std::path::{
    Path,
    PathBuf,
};
use std::time::{
    Duration,
    SystemTime,
};

/// Captures the invocation of a repository's working directory,
/// as the transaction does.
fn capture_of(repo: &Path) -> InvocationCapture {
    let context: GitContext = git_context();
    let layout = capture_invocation_layout(&context, repo, false).expect("layout");
    return capture_invocation_base(&context, repo, layout).expect("capture");
}

/// The facts one invocation's shadow is made from.
fn template_of(repo: &Path) -> ShadowTemplate {
    return ShadowTemplate::of(&git_context(), &capture_of(repo).layout).expect("template");
}

/// A repository with one commit on `main`.
fn one_commit_repository(
    root: &Path,
    name: &str,
) -> PathBuf {
    let repo: PathBuf = repository(root, name);
    std::fs::write(repo.join("a.txt"), "a\n").expect("a");
    git(repo.as_path(), &["add", "a.txt"]);
    git(repo.as_path(), &["commit", "--quiet", "--message=a"]);
    return repo;
}

/// Everything a shadow holds,
/// by name,
/// with what a link points at,
/// sorted so two shadows compare entry for entry.
fn shape_of(directory: &Path) -> Vec<String> {
    let mut shape: Vec<String> = Vec::new();
    let mut pending: Vec<PathBuf> = vec![PathBuf::from("")];
    while let Some(relative) = pending.pop() {
        let reading: PathBuf = directory.join(&relative);
        let Ok(entries) = std::fs::read_dir(reading.as_path()) else {
            continue;
        };
        for entry in entries.flatten() {
            let name: String = entry.file_name().to_string_lossy().into_owned();
            let child: PathBuf = relative.join(&name);
            let metadata = std::fs::symlink_metadata(entry.path()).expect("metadata");
            if metadata.file_type().is_symlink() {
                let target = std::fs::read_link(entry.path()).expect("target");
                shape.push(format!("link {name}: {}", target.display()));
                continue;
            }
            if metadata.is_dir() {
                shape.push(format!("dir  {name}"));
                pending.push(child);
                continue;
            }
            let bytes = std::fs::read(entry.path()).expect("bytes");
            shape.push(format!(
                "file {name}: {} bytes {:x}",
                bytes.len(),
                bytes.len()
            ));
        }
    }
    shape.sort();
    return shape;
}

/// One member the fill made for a repository.
fn a_member(repo: &Path) -> (ShadowTemplate, PathBuf) {
    let template: ShadowTemplate = template_of(repo);
    let member: Option<PathBuf> = fill(&git_context(), &template).expect("fill");
    return (template, member.expect("a member"));
}

/// Set an entry's modification time to `back` before now.
fn age(
    path: &Path,
    back: Duration,
) {
    std::fs::File::open(path)
        .expect("open")
        .set_modified(SystemTime::now() - back)
        .expect("set modification time");
}

/// What:
///  Places the last mark of a drawn tree in the past on both paths the sweep can read.
/// Why:
///  The elapsed clock cannot be set back past the beginning of this boot.
///  A wall reading without a boot identity gives the fixture an age even on a newly started machine.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// age(tree, back); writeReading(tree, wallReadingBefore(back));
/// ```
fn last_mark_ago(
    tree: &Path,
    back: Duration,
) {
    assert!(renewed_at(tree).is_some(), "the draw left no reading");
    age(tree, back);
    a_reading_of(
        tree,
        &ClaimTime::from_parts("", Duration::ZERO, wall_reading_before(back)),
    );
}

/// What:
///  A draw hands out a tree that is what a creation makes,
///  takes it out of the pool,
///  and answers the claim's own question with nothing to refuse.
/// Why:
///  This is the whole of the option:
///  the rename a commit waited for has happened before the commit asked,
///  and the tree is still the tree every check a claim makes accepts.
#[test]
fn a_draw_hands_out_what_a_creation_makes_and_takes_it_out_of_the_pool() {
    let root: PathBuf = fixture("shadow-drawn-hand-out");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let (template, member) = a_member(repo.as_path());
    let drawn: PathBuf = draw(&git_context(), &template)
        .expect("a draw")
        .expect("a drawn tree");
    assert_eq!(
        drawn_members(drawn_root(&template).as_path()),
        vec![drawn.clone()],
        "the drawn folder holds it"
    );
    assert!(
        members(pool_root(&template).as_path()).is_empty(),
        "the pool gave it up to the draw"
    );
    assert_eq!(
        refusal(&template, drawn.as_path()).expect("a check"),
        None,
        "the drawn tree is what a claim accepts"
    );
    assert_ne!(
        drawn.as_path(),
        member.as_path(),
        "the tree is at a name of its own"
    );
    let created: PathBuf = root.join("created");
    let mut clock: BuildPartClock = BuildPartClock::begin("test");
    create_shadow_template(&git_context(), &template, created.as_path(), &mut clock)
        .expect("creation");
    assert_eq!(
        shape_of(drawn.as_path()),
        shape_of(created.as_path()),
        "a drawn tree is a creation's tree"
    );
    remove(root.as_path());
}

/// What:
///  A pool with no member gives the draw nothing to hand out,
///  and the drawn folder stays empty.
#[test]
fn an_empty_pool_gives_the_draw_nothing() {
    let root: PathBuf = fixture("shadow-drawn-empty");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let template: ShadowTemplate = template_of(repo.as_path());
    assert_eq!(
        draw(&git_context(), &template).expect("a draw"),
        None,
        "nothing to draw"
    );
    assert!(
        drawn_members(drawn_root(&template).as_path()).is_empty(),
        "and nothing is drawn"
    );
    remove(root.as_path());
}

/// What:
///  A member that is not the tree a creation would make is refused,
///  removed,
///  and the draw answers nothing rather than handing over a tree this invocation cannot use.
/// Why:
///  A drawn tree is checked before it is handed out,
///  so a commit that asks is never handed a tree it would have to refuse,
///  and the pool is repaired on the service's time instead of a commit's.
#[test]
fn a_member_a_creation_would_not_make_is_refused_and_removed() {
    let root: PathBuf = fixture("shadow-drawn-refused");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let (template, member) = a_member(repo.as_path());
    std::fs::write(
        member.join("stray").as_path(),
        b"left by a use no claim can trust",
    )
    .expect("a stray entry");
    assert_eq!(
        draw(&git_context(), &template).expect("a draw"),
        None,
        "the only member is refused"
    );
    assert!(
        members(pool_root(&template).as_path()).is_empty(),
        "the refused member is removed"
    );
    assert!(
        drawn_members(drawn_root(&template).as_path()).is_empty(),
        "and nothing is drawn"
    );
    remove(root.as_path());
}

/// What:
///  A refused member beside a good one leaves the draw a tree the claim's question accepts.
/// Why:
///  A draw examines the pool's members in the order the folder lists them,
///  so it removes what it refuses and goes on to the next,
///  exactly as a claim does.
#[test]
fn a_refused_member_beside_a_good_one_leaves_a_tree_the_claim_accepts() {
    let root: PathBuf = fixture("shadow-drawn-beside");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let (template, first) = a_member(repo.as_path());
    let second: PathBuf = fill(&git_context(), &template)
        .expect("a second fill")
        .expect("a second member");
    std::fs::write(
        first.join("stray").as_path(),
        b"left by a use no claim can trust",
    )
    .expect("a stray entry");
    let drawn: PathBuf = draw(&git_context(), &template)
        .expect("a draw")
        .expect("a drawn tree");
    assert_eq!(
        refusal(&template, drawn.as_path()).expect("a check"),
        None,
        "the drawn tree is what a claim accepts"
    );
    assert!(
        [first.as_path(), second.as_path()].contains(&drawn.as_path())
            || drawn.starts_with(drawn_root(&template)),
        "the drawn tree came out of the pool"
    );
    remove(root.as_path());
}

/// What:
///  A tree nothing renewed is swept,
///  and a tree a command still renews is left.
/// Why:
///  This is the whole of how a tree in use is told from an abandoned one:
///  a command that stopped renews nothing,
///  and the age it goes at is the age of the scratch tree it would have held instead.
#[test]
fn a_tree_nothing_renewed_is_swept_and_a_fresh_one_is_left() {
    let root: PathBuf = fixture("shadow-drawn-sweep");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let (template, _member) = a_member(repo.as_path());
    let held: PathBuf = draw(&git_context(), &template)
        .expect("a draw")
        .expect("a drawn tree");
    std::fs::create_dir(drawn_root(&template).join("drawn-abandoned").as_path())
        .expect("a tree nothing renews");
    let abandoned: PathBuf = drawn_root(&template).join("drawn-abandoned");
    age(
        abandoned.as_path(),
        nothing_holds_after() + Duration::from_secs(60),
    );
    let removed: Vec<PathBuf> = sweep_drawn(template.common_dir.as_path(), SystemTime::now());
    assert_eq!(
        removed,
        vec![abandoned.clone()],
        "the tree nothing renewed goes"
    );
    assert!(!abandoned.exists(), "and it is not there");
    assert!(held.exists(), "the tree a command is holding stays");
    // The last tree of a worktree takes its folder with it, so a worktree that is gone leaves nothing behind.
    last_mark_ago(
        held.as_path(),
        nothing_holds_after() + Duration::from_secs(60),
    );
    let removed_again: Vec<PathBuf> = sweep_drawn(template.common_dir.as_path(), SystemTime::now());
    assert_eq!(
        removed_again,
        vec![held],
        "the held tree goes once nothing renews it"
    );
    assert!(
        std::fs::symlink_metadata(drawn_root(&template).as_path()).is_err(),
        "and the worktree's folder with it"
    );
    remove(root.as_path());
}

/// What:
///  A tree the service hands a commit is not swept for the age it carried out of the pool,
///  stays through a forward wall clock step before the client takes it,
///  and the commit that was handed it builds in it and writes its ref store there.
/// Why:
///  A pool member stands in the pool until a commit takes one,
///  so a repository nobody committed in for longer than the sweep's bound holds a member already past it,
///  and the draw's one `rename` keeps that member's modification time (`draw`).
///  The renewal a commit holds its tree with beats for the first time `SCRATCH_REFRESH_EVERY` after it starts,
///  and the landing sweep of the repository's service sweeps every worktree's drawn folder by that age
///  (`service_repository_scratch_sweep.rs`,
///  `sweep_drawn`),
///  so a sweep that runs between the hand-out and the commit's first write would remove the tree the commit was told to build in.
///  The stock is asked here as the service asks it,
///  so the moment this control needs,
///  the answer and then a sweep of the repository,
///  is fixed and never raced.
#[test]
fn a_tree_handed_to_a_commit_is_not_swept_for_the_age_it_carried_out_of_the_pool() {
    let root: PathBuf = fixture("shadow-drawn-handed-then-swept");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let context: GitContext = git_context();
    let layout = capture_invocation_layout(&context, repo.as_path(), false).expect("layout");
    let capture: InvocationCapture =
        capture_invocation_base(&context, repo.as_path(), layout).expect("capture");
    let template: ShadowTemplate = ShadowTemplate::of(&context, &capture.layout).expect("template");
    let member: PathBuf = fill(&context, &template)
        .expect("a fill")
        .expect("a member");
    // The machine stood idle long enough that the member the pool holds is already past the bound.
    age(
        member.as_path(),
        nothing_holds_after() + Duration::from_secs(60),
    );
    assert!(
        nothing_holds(member.as_path(), SystemTime::now()),
        "the member the pool holds is already past the bound"
    );
    let drawn: PathBuf = draw(&context, &template)
        .expect("a draw")
        .expect("a drawn tree");
    let stock: std::sync::Arc<DrawnShadows> = DrawnShadows::none_yet();
    stock.note_ready(drawn.clone());
    let handed: PathBuf = stock
        .hand_out()
        .expect("the service answered with the tree it drew");
    // What the landing sweep does while the commit that was handed this tree builds its first part.
    let swept: Vec<PathBuf> = sweep_drawn(template.common_dir.as_path(), SystemTime::now());
    assert!(
        swept.is_empty(),
        "a tree handed to a commit must not be removed by the sweep: {swept:?}"
    );
    assert!(
        !nothing_holds(handed.as_path(), SystemTime::now()),
        "the bound counts from the moment the tree is somebody's, not from the member it was drawn from"
    );
    // The service has already offered the tree. The client has not taken it or started its renewals.
    // A concurrent sweep sees a wall clock beyond a whole lease even though this boot barely advanced.
    let resumed = SystemTime::now()
        + nothing_holds_after()
        + crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_location_renewal::SCRATCH_REFRESH_EVERY;
    let swept_after_resume = sweep_drawn(template.common_dir.as_path(), resumed);
    assert!(
        swept_after_resume.is_empty(),
        "a wall clock step took the offered tree before the commit could use it: {swept_after_resume:?}"
    );
    let socket: PathBuf = a_stand_in_a_drawn_tree("handed-then-swept", handed.as_path());
    let scratch: PathBuf = root.join("scratch");
    std::fs::create_dir(scratch.as_path()).expect("the commit's scratch tree");
    let shadow: PathBuf = scratch.join("shadow");
    let mut clock: BuildPartClock = BuildPartClock::begin("test");
    let taken: crate::asking_the_commit_service_to_save_a_commit::creating_the_hidden_git_folder_one_commit_is_prepared_in::shadow_create::ShadowTree =
        crate::asking_the_commit_service_to_save_a_commit::creating_the_hidden_git_folder_one_commit_is_prepared_in::shadow_create::take_or_create_shadow(
            &context,
            repo.as_path(),
            &capture,
            shadow.as_path(),
            scratch.as_path(),
            false,
            &mut clock,
            &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind::Path(socket),
        )
        .expect("the commit's shadow, built where the service said");
    assert_eq!(
        taken.path, handed,
        "the commit built in the tree it was handed"
    );
    assert!(
        taken.handed.is_some(),
        "and the commit holds it, so its renewal keeps it"
    );
    assert!(
        handed.join("HEAD").exists(),
        "the commit's own ref store is written in that tree"
    );
    drop(taken);
    remove(root.as_path());
}

/// What:
///  A tree a command holds is kept when the wall clock stands a whole renewal span past the tree's bound,
///  which is the moment time synchronisation leaves after a machine resumes from a longer suspend.
/// Why:
///  A command that holds a tree renews it every `SCRATCH_REFRESH_EVERY`
///  (`service_scratch_renewal.rs`),
///  so the bound leaves a margin of one renewal span over the tree's own mark,
///  and a wall clock that steps forward by more
///  than that margin makes a live tree read as one nothing renewed.
///  The sweep is asked for the moment such a step leaves,
///  and the tree the commit builds in must still be there.
#[test]
fn a_tree_a_command_holds_is_kept_when_the_wall_clock_steps_forward() {
    let root: PathBuf = fixture("shadow-drawn-stepped-clock");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let (template, _member) = a_member(repo.as_path());
    let held: PathBuf = draw(&git_context(), &template)
        .expect("a draw")
        .expect("a drawn tree");
    // The commit the tree was handed holds it, and the renewal marks it before this call returns.
    let _held: HandedShadow = HandedShadow::hold(held.clone()).expect("the tree is held");
    assert!(
        renewed_at(held.as_path()).is_some(),
        "the renewal wrote the reading the sweep judges this tree by"
    );
    // A machine that resumed from a suspend longer than the margin
    // asks every sweep for a moment a whole renewal span past the bound.
    let stepped: SystemTime = SystemTime::now()
        + nothing_holds_after()
        + crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::scratch_location_renewal::SCRATCH_REFRESH_EVERY;
    let swept: Vec<PathBuf> = sweep_drawn(template.common_dir.as_path(), stepped);
    assert!(
        swept.is_empty(),
        "a tree a live command holds is kept whatever the wall clock reads: {swept:?}"
    );
    // A century of wall clock is a step no machine is given, and the tree is still somebody's: no step takes it now.
    let a_century: Duration =
        crate::waits_logs_names_and_checksums_used_everywhere::saving_files_so_a_crash_leaves_no_half_file::a_private_scratch_folder_and_the_stale_entries_a_sweep_removes::SCRATCH_STALE_AFTER * (365 * 100);
    let swept_again: Vec<PathBuf> =
        sweep_drawn(template.common_dir.as_path(), SystemTime::now() + a_century);
    assert!(
        swept_again.is_empty(),
        "no step of the wall clock takes a tree a live command holds: {swept_again:?}"
    );
    assert!(
        held.exists(),
        "and the tree the commit builds in is still there"
    );
    remove(root.as_path());
}

/// A made-up boot reading of this machine,
/// which is the boot a command that stopped ran in.
const A_BOOT_THIS_MACHINE_IS_NO_LONGER_IN: &str = "018e7a1c4d5b6f708192a3b4c5d6e7f8";

/// What:
///  A made-up machine identity a control gives its own host through the seam.
/// Why:
///  A reading that names another boot is compared with this host's own only where both name one machine,
///  so a control states the machine it runs on instead of reading one the host may not have.
const A_MACHINE_THIS_CONTROL_GIVES_THE_HOST: &str = "0123456789abcdef0123456789abcdef";

/// The wall reading `back` before now,
/// which is how a control states how long ago a renewal was made.
fn wall_reading_before(back: Duration) -> Duration {
    let now: Duration = SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("a moment after the epoch");
    return now.saturating_sub(back);
}

/// What:
///  Writes a renewal reading beside a tree,
///  as the renewal of a command that stopped would have left it.
/// Why:
///   The reading is the clock the sweep judges a held tree by,
///  and a control cannot wait a whole bound out,
///  so it writes the reading that renewal would have written,
///  as of the moment it names.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// writeReading(tree, ClaimTime.fromParts(boot, monotonic, wall));
/// ```
fn a_reading_of(
    tree: &Path,
    at: &ClaimTime,
) {
    replace_private_file_unsynced(renewed_record_of(tree).as_path(), at.encode().as_bytes())
        .expect("a renewal reading beside the tree");
}

/// What:
///  A tree whose command stopped goes a bound after its last renewal and never before,
///  and a reading of a boot this machine is no longer in goes at once.
/// Why:
///  The reading is the whole of what keeps a tree,
///  so what proves the bound still means something is a tree renewed just inside it being kept
///  beside one renewed past it being removed.
///  A reading a host wrote where it has no boot reading falls back to the wall clock,
///  which is what lets a control state an age it cannot wait out.
///  A restart ended every command that could have held a tree,
///  so a reading of an earlier boot of this machine is a tree nobody holds.
///  The boot is compared with this machine's only where both readings name one machine,
///  so the control gives its host a machine identity through the seam (`test_machine`),
///  which is what makes its three trees judged the same on every host,
///  and the host that reads none is the control beside this one.
#[test]
fn a_tree_whose_command_stopped_goes_a_bound_after_its_last_renewal() {
    // This thread's host, as the sweep's own reading sees it: a machine of its own, whatever the real host has.
    monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_machine_id_test_support::inject(
        A_MACHINE_THIS_CONTROL_GIVES_THE_HOST,
    );
    let root: PathBuf = fixture("shadow-drawn-reading-bound");
    let folder: PathBuf = root.join("drawn-folder");
    std::fs::create_dir(folder.as_path()).expect("the worktree's drawn folder");
    let inside: PathBuf = folder.join("drawn-inside-the-bound");
    std::fs::create_dir(inside.as_path()).expect("a tree renewed inside the bound");
    a_reading_of(
        inside.as_path(),
        &ClaimTime::from_parts(
            "",
            Duration::ZERO,
            wall_reading_before(nothing_holds_after() - Duration::from_secs(60)),
        ),
    );
    let past: PathBuf = folder.join("drawn-past-the-bound");
    std::fs::create_dir(past.as_path()).expect("a tree renewed past the bound");
    a_reading_of(
        past.as_path(),
        &ClaimTime::from_parts(
            "",
            Duration::ZERO,
            wall_reading_before(nothing_holds_after() + Duration::from_secs(1)),
        ),
    );
    let another_boot: PathBuf = folder.join("drawn-of-another-boot");
    std::fs::create_dir(another_boot.as_path()).expect("a tree renewed in a boot that ended");
    a_reading_of(
        another_boot.as_path(),
        &ClaimTime::from_parts(
            A_BOOT_THIS_MACHINE_IS_NO_LONGER_IN,
            Duration::ZERO,
            wall_reading_before(Duration::ZERO),
        )
        .on_machine(
            monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_and_the_readers_own_facts::current_machine_id(),
        ),
    );
    let removed: Vec<PathBuf> = sweep_drawn_folder(folder.as_path(), SystemTime::now());
    assert!(
        removed.contains(&past),
        "a tree renewed past the bound goes: {removed:?}"
    );
    assert!(
        removed.contains(&another_boot),
        "a tree of a boot this machine is no longer in goes at once: {removed:?}"
    );
    assert!(
        !removed.contains(&inside),
        "a tree renewed inside the bound stays: {removed:?}"
    );
    assert!(inside.exists(), "and the tree is still there");
    remove(root.as_path());
}

/// What:
///  Where the host reads no machine identity of its own,
///  a reading that names another boot is judged by its renewal alone:
///  the tree inside the bound stays and the tree past it goes.
/// Why:
///  A boot ID alone cannot say a tree's command is gone,
///  because two hosts that share one work directory have unrelated ones (`claim_time.rs`),
///  and a container commonly reads no machine identity at all,
///  which is the state the gate's container met on 2026-12-04.
///  The seam gives this thread the empty identity such a host reads,
///  so the control holds on every host:
///  a tree nobody holds stays one bound longer and is then removed,
///  so nothing is lost,
///  and the bound is what takes it and never a comparison the host cannot make.
#[test]
fn a_tree_of_another_boot_on_a_host_with_no_machine_identity_goes_by_its_renewal_alone() {
    // The machine identity this thread reads, which is the empty text a host with no machine identity file answers.
    monochromatic_starting_and_watching_programs::which_programs_are_running_and_since_when::holder_identity_parts_machine_id_test_support::inject("");
    let root: PathBuf = fixture("shadow-drawn-reading-no-machine");
    let folder: PathBuf = root.join("drawn-folder");
    std::fs::create_dir(folder.as_path()).expect("the worktree's drawn folder");
    let inside: PathBuf = folder.join("drawn-inside-the-bound");
    std::fs::create_dir(inside.as_path()).expect("a tree renewed inside the bound");
    a_reading_of(
        inside.as_path(),
        &ClaimTime::from_parts(
            A_BOOT_THIS_MACHINE_IS_NO_LONGER_IN,
            Duration::ZERO,
            wall_reading_before(nothing_holds_after() - Duration::from_secs(60)),
        ),
    );
    let past: PathBuf = folder.join("drawn-past-the-bound");
    std::fs::create_dir(past.as_path()).expect("a tree renewed past the bound");
    a_reading_of(
        past.as_path(),
        &ClaimTime::from_parts(
            A_BOOT_THIS_MACHINE_IS_NO_LONGER_IN,
            Duration::ZERO,
            wall_reading_before(nothing_holds_after() + Duration::from_secs(1)),
        ),
    );
    let removed: Vec<PathBuf> = sweep_drawn_folder(folder.as_path(), SystemTime::now());
    assert_eq!(
        removed,
        vec![past.clone()],
        "a boot this host cannot place is judged by its renewal alone: {removed:?}"
    );
    assert!(
        inside.exists(),
        "and the tree inside the bound is still there"
    );
    remove(root.as_path());
}

/// What:
///  A drawn tree nobody took is still removed once its bound has passed,
///  and the bound that removes it counts from the draw.
/// Why:
///  The draw marks the tree it drew as used,
///  and that mark is the only thing that keeps it,
///  so a control whose member is a whole bound older than the draw,
///  and which then finds the tree gone a bound after the draw,
///  proves the mark did not turn the bound into never.
///  Without it the control above would pass for a wrapper that stopped sweeping drawn trees at all.
#[test]
fn a_drawn_tree_nobody_took_is_removed_once_its_bound_has_passed() {
    let root: PathBuf = fixture("shadow-drawn-bound");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let (template, member) = a_member(repo.as_path());
    // The member stood in the pool longer than a bound, so a draw that marked nothing would leave a tree that is already old.
    age(
        member.as_path(),
        nothing_holds_after() + Duration::from_secs(60),
    );
    let drawn: PathBuf = draw(&git_context(), &template)
        .expect("a draw")
        .expect("a drawn tree");
    assert!(
        !nothing_holds(drawn.as_path(), SystemTime::now()),
        "the draw marked the tree as drawn now"
    );
    // Nobody takes it, and the bound passes with it standing there.
    last_mark_ago(
        drawn.as_path(),
        nothing_holds_after() + Duration::from_secs(1),
    );
    let removed: Vec<PathBuf> = sweep_drawn(template.common_dir.as_path(), SystemTime::now());
    assert_eq!(
        removed,
        vec![drawn.clone()],
        "a drawn tree nobody took goes once its bound has passed"
    );
    assert!(
        std::fs::symlink_metadata(drawn.as_path()).is_err(),
        "and it is not there"
    );
    remove(root.as_path());
}

/// What:
///  A tree a command takes hold of is marked as held in the moment it is taken,
///  and never a whole renewal span later.
/// Why:
///  This is the half of the window the draw's own mark does not close:
///  a tree that sat in the service's stock for longer than the bound is past it at the instant the answer names it,
///  so the command that holds it must say so before its first renewal,
///  which `SCRATCH_REFRESH_EVERY` puts an hour away (`service_scratch_renewal.rs`).
///  The pace here is the one a commit uses,
///  so the only renewal this control can see is the one a take makes at once.
#[test]
fn a_held_tree_is_marked_as_held_the_moment_it_is_taken() {
    let root: PathBuf = fixture("shadow-drawn-held-now");
    let tree: PathBuf = root.join("drawn-handed-over");
    std::fs::create_dir(tree.as_path()).expect("a tree to hold");
    age(
        tree.as_path(),
        nothing_holds_after() + Duration::from_secs(60),
    );
    let _held: HandedShadow = HandedShadow::hold(tree.clone()).expect("the tree is held");
    assert!(
        !nothing_holds(tree.as_path(), SystemTime::now()),
        "a tree that is somebody's is marked as used the moment it is taken"
    );
    remove(root.as_path());
}

/// What:
///  The removal of a worktree removes the trees of its own folder that nothing renewed,
///  and leaves the tree a commit is running in.
/// Why:
///  A removal that took a live commit's tree would take the ref store that commit had just written there,
///  and the commit would report a failure real Git did not have.
#[test]
fn a_removal_leaves_the_tree_a_commit_holds_and_takes_the_one_nobody_renewed() {
    let root: PathBuf = fixture("shadow-drawn-removal");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let (template, _member) = a_member(repo.as_path());
    let held: PathBuf = draw(&git_context(), &template)
        .expect("a draw")
        .expect("a drawn tree");
    let other: PathBuf = drawn_root(&template).join("drawn-by-a-command-that-stopped");
    std::fs::create_dir(other.as_path()).expect("a tree nothing renews");
    age(
        other.as_path(),
        nothing_holds_after() + Duration::from_secs(60),
    );
    let removed: Vec<PathBuf> = sweep_drawn_of(
        template.common_dir.as_path(),
        template.git_dir.as_path(),
        SystemTime::now(),
    );
    assert_eq!(removed, vec![other], "only the tree nothing renewed goes");
    assert!(
        held.exists(),
        "the tree a commit is running in is still there"
    );
    remove(root.as_path());
}

/// What:
///  A stand-in service at a socket of its own that hands out one drawn tree,
///  and the socket's path.
/// Why:
///  The hand-out is one exchange,
///  and a control of the tree a commit was handed needs a service that hands out exactly one.
///  The socket sits in a short folder because one socket address holds 107 bytes and a fixture root does not.
///
/// In TS you'd write (pseudocode):
/// ```ts
/// const socket = aStandInADrawnTree('refused', tree);
/// ```
fn a_stand_in_a_drawn_tree(
    name: &str,
    tree: &Path,
) -> PathBuf {
    let folder: PathBuf = std::env::var_os("HOME")
        .map(PathBuf::from)
        .expect("a home directory")
        .join("temp/agent")
        .join(format!("drawn{}", std::process::id()))
        .join(name);
    std::fs::create_dir_all(folder.as_path()).expect("the short folder");
    monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::track_for_this_thread(
        folder
            .parent()
            .expect("the folder's parent")
            .to_path_buf()
            .as_path(),
    );
    let socket: PathBuf = folder.join("service.sock");
    let listener: UnixListener = UnixListener::bind(socket.as_path()).expect("a stand-in socket");
    let handed: PathBuf = tree.to_path_buf();
    std::thread::spawn(move || {
        let Ok((stream, _address)) = listener.accept() else {
            return;
        };
        let mut writer = stream
            .try_clone()
            .expect("the second half of the connection");
        let welcome: String = format!(
            "{}\n",
            encode_service(&ServiceMessage::Welcome {
                version:
                    crate::waits_logs_names_and_checksums_used_everywhere::the_checked_message_values_and_the_commands_a_failure_gives::service_protocol_messages_and_name_checks::PROTOCOL_VERSION,
                release: Some(String::from("test"))
            })
        );
        if writer.write_all(welcome.as_bytes()).is_err() {
            return;
        }
        let mut reader: BufReader<std::os::unix::net::UnixStream> = BufReader::new(stream);
        let mut line: String = String::new();
        if reader.read_line(&mut line).is_err() {
            return;
        }
        let answer: String = encode_service(&ServiceMessage::Drawn {
            tree: handed,
        });
        let _sent = writer.write_all(format!("{answer}\n").as_bytes());
    });
    return socket;
}

/// What:
///  A tree a commit holds is renewed while the value lives,
///  so the sweep finds it fresh however long the commit runs.
/// Why:
///  The renewal is the whole of the evidence that a command still runs,
///  so a control that watches one renewal happen proves the sweep's question is answerable
///  without a lock and without asking any process.
#[test]
fn a_held_tree_is_renewed_while_its_command_lives() {
    let root: PathBuf = fixture("shadow-drawn-renewal");
    let tree: PathBuf = root.join("drawn-renewed");
    std::fs::create_dir(tree.as_path()).expect("a tree to hold");
    let _held: HandedShadow =
        HandedShadow::hold_renewed_every(tree.clone(), Duration::from_millis(10))
            .expect("the tree is held");
    age(tree.as_path(), Duration::from_secs(60));
    let aged: SystemTime = std::fs::symlink_metadata(tree.as_path())
        .expect("metadata")
        .modified()
        .expect("a time");
    std::thread::sleep(Duration::from_millis(120));
    let renewed: SystemTime = std::fs::symlink_metadata(tree.as_path())
        .expect("metadata")
        .modified()
        .expect("a time");
    assert!(
        renewed > aged,
        "a held tree is renewed while its command lives"
    );
}

/// What:
///  A tree the service took is left for the service to remove,
///  and one the service did not take is removed beside the command.
/// Why:
///  The service removes the trees a request named once that landing is over,
///  and a removal on both sides at once would report a directory that is already gone;
///  a request the service never took leaves the tree nothing else knows about,
///  so the command that asked must remove it.
#[test]
fn a_tree_the_service_took_is_left_to_the_service_and_one_it_did_not_is_removed() {
    let root: PathBuf = fixture("shadow-drawn-release");
    let taken: PathBuf = root.join("drawn-taken");
    std::fs::create_dir(taken.as_path()).expect("a tree the service takes");
    let mut held: HandedShadow = HandedShadow::hold(taken.clone()).expect("the tree is held");
    held.the_service_removes_it();
    drop(held);
    let removed: PathBuf = root.join("drawn-released");
    std::fs::create_dir(removed.as_path()).expect("a tree the command releases");
    drop(HandedShadow::hold(removed.clone()));
    assert!(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until(&|| {
            return std::fs::symlink_metadata(removed.as_path()).is_err();
        }),
        "a tree the service did not take is removed beside the command"
    );
    assert!(
        taken.exists(),
        "a tree the service took is still there for the service to remove"
    );
    remove(root.as_path());
}

/// What:
///  A commit that concludes a merge,
///  a cherry-pick or a revert is never handed a drawn tree,
///  and a reftable repository or a worktree that keeps its own `info` is never handed one either.
/// Why:
///   The landing of a conclusion compares the state Git left in the shadow with the copy it kept,
///  reading the shadow at the path the commit's own scratch tree holds,
///  so a tree used where it stands is not one that comparison can name yet.
///  The other two cases are shadows no draw makes
///  (`shadow_pool_member.rs`,
///  `shadow_drawn.rs`).
#[test]
fn a_conclusion_commit_or_a_shadow_no_draw_makes_is_never_handed_a_tree() {
    let root: PathBuf = fixture("shadow-drawn-gates");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let template: ShadowTemplate = template_of(repo.as_path());
    assert!(
        may_be_handed_a_tree(&template, false),
        "an ordinary commit of a files-backend repository is one the service may serve"
    );
    assert!(
        !may_be_handed_a_tree(&template, true),
        "a commit that concludes something is not"
    );
    let reftable: ShadowTemplate = ShadowTemplate {
        ref_format: crate::reading_what_git_saved_on_disk::what_preparing_and_landing_a_commit_agree_on_and_when_it_was_captured::transaction_journal::RefFormat::Reftable,
        ..template_of(repo.as_path())
    };
    assert!(
        !may_be_handed_a_tree(&reftable, false),
        "a reftable repository's shadow is Git's own tables"
    );
    remove(root.as_path());
}

/// What:
///  A drawn tree this invocation's own check refuses is released and the commit takes the pool's member.
/// Why:
///   The service's check of a member is the fill's,
///  and this commit's facts are what decide:
///  a repository that changed between the draw and the claim is refused here and never used,
///  the tree is handed back in the background,
///  and the commit goes on to the paths it knows instead of failing.
#[test]
fn a_drawn_tree_this_invocation_refuses_is_released_and_the_pool_serves_the_commit() {
    let root: PathBuf = fixture("shadow-drawn-refused-at-the-hand-out");
    let repo: PathBuf = one_commit_repository(root.as_path(), "repo");
    let context: GitContext = git_context();
    let layout = capture_invocation_layout(&context, repo.as_path(), false).expect("layout");
    let capture: InvocationCapture =
        capture_invocation_base(&context, repo.as_path(), layout).expect("capture");
    let template: ShadowTemplate = ShadowTemplate::of(&context, &capture.layout).expect("template");
    let member: PathBuf = fill(&context, &template)
        .expect("a fill")
        .expect("a member");
    let refused: PathBuf = drawn_root(&template).join("drawn-00000000000000000000000000000004");
    std::fs::create_dir_all(refused.as_path()).expect("a drawn tree");
    std::fs::write(
        refused.join("stray").as_path(),
        b"left by a use no claim can trust",
    )
    .expect("a stray entry");
    let socket: PathBuf = a_stand_in_a_drawn_tree("refused", refused.as_path());
    let scratch: PathBuf = root.join("scratch");
    std::fs::create_dir(scratch.as_path()).expect("the commit's scratch tree");
    let shadow: PathBuf = scratch.join("shadow");
    let mut clock: BuildPartClock = BuildPartClock::begin("test");
    let taken: crate::asking_the_commit_service_to_save_a_commit::creating_the_hidden_git_folder_one_commit_is_prepared_in::shadow_create::ShadowTree =
        crate::asking_the_commit_service_to_save_a_commit::creating_the_hidden_git_folder_one_commit_is_prepared_in::shadow_create::take_or_create_shadow(
            &context,
            repo.as_path(),
            &capture,
            shadow.as_path(),
            scratch.as_path(),
            false,
            &mut clock,
            &crate::what_the_wrapper_and_the_commit_helper_say_to_each_other::finding_starting_and_ending_the_commit_service_and_removing_the_scratch_tree_after_its_landing::service_server_socket_address::Bind::Path(socket),
        )
        .expect("a shadow");
    assert_eq!(
        taken.path, shadow,
        "the pool's member is the tree the commit builds in"
    );
    assert!(
        taken.handed.is_none(),
        "and nothing is handed back by the commit's own end"
    );
    assert!(
        members(pool_root(&template).as_path()).is_empty(),
        "the member this commit took is the one it used"
    );
    assert!(!member.exists(), "and it is no longer a member");
    assert!(
        monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::the_bounds_a_controls_wait_gives_up_under::wait_until(&|| {
            return std::fs::symlink_metadata(refused.as_path()).is_err();
        }),
        "the tree this invocation refused is released beside the command"
    );
    remove(root.as_path());
}

/// What:
///  A drawn tree a live command holds is not swept for its age,
///  and the same tree is swept once that command lets it go.
/// Why:
///  The age a sweep reads is a wall clock's arithmetic,
///  and a tree a live commit builds in must survive any age that clock gives it.
///  The claim the holder keeps on the tree's own directory is what a sweep reads before removing,
///  and the kernel ends it when the holder ends (`tree_held_by_a_live_process.rs`).
#[test]
fn a_tree_a_live_command_holds_is_not_swept_for_its_age() {
    let root: PathBuf = fixture("shadow-drawn-claim-keeps");
    let folder: PathBuf = drawn_root_for(root.as_path(), root.as_path());
    std::fs::create_dir_all(folder.as_path()).expect("the drawn folder");
    let tree: PathBuf = folder.join("drawn-claimed");
    std::fs::create_dir(tree.as_path()).expect("a tree");
    let mut held: HandedShadow = HandedShadow::hold(tree.clone()).expect("the tree is held");
    // The reading is taken away and the tree aged past the bound, so the age alone says it may go.
    let _removed: std::io::Result<()> =
        std::fs::remove_file(renewed_record_of(tree.as_path()).as_path());
    age(
        tree.as_path(),
        nothing_holds_after() + Duration::from_secs(60),
    );
    assert!(
        nothing_holds(tree.as_path(), SystemTime::now()),
        "the age alone says the tree may go, which is the case this control is about"
    );
    let swept: Vec<PathBuf> = sweep_drawn_of(root.as_path(), root.as_path(), SystemTime::now());
    assert!(
        swept.is_empty() && tree.is_dir(),
        "a tree a live command holds is not swept for its age: {swept:?}"
    );
    // The service is the one that removes this tree in its own life, so the drop here releases only the claim.
    held.the_service_removes_it();
    drop(held);
    let swept_after: Vec<PathBuf> =
        sweep_drawn_of(root.as_path(), root.as_path(), SystemTime::now());
    assert_eq!(
        swept_after,
        vec![tree.clone()],
        "once the holder ends, the tree goes by its age"
    );
    assert!(
        std::fs::symlink_metadata(tree.as_path()).is_err(),
        "and the tree is gone"
    );
    remove(root.as_path());
}
