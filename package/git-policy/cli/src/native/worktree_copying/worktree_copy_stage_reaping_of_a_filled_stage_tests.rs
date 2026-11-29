//! Controls of the stage reaping against what stands at a stage's name and against the commands
//! still filling it:
//! a live command's fill,
//! a link at the name,
//! a folder that cannot be removed,
//! and a record whose claim cannot be looked up.

use super::*;
use crate::private_storage::create_private_directory;
use crate::test_support::{
    dead_copy_owner,
    fixture,
    remove,
};
use crate::worktree_copy_journal::journal_root;
use crate::worktree_copy_owed_taking::take_the_copy;
use crate::worktree_copy_owner::CopyOwner;
use crate::worktree_copy_stage_claim::{
    StageClaim,
    claim_stage_for_add_as,
};
use std::os::unix::fs::{
    PermissionsExt,
    symlink,
};

/// A common directory and a destination parent beside it,
/// as an add into `worktrees/topic` would use.
fn scene(name: &str) -> (PathBuf, PathBuf, PathBuf) {
    let root: PathBuf = fixture(name);
    let common: PathBuf = root.join("common");
    let worktrees: PathBuf = root.join("worktrees");
    std::fs::create_dir_all(common.as_path()).expect("common");
    std::fs::create_dir_all(worktrees.as_path()).expect("worktrees");
    return (root, common, worktrees.join("topic"));
}

/// The claim an interrupted add left,
/// with the record beside it that says an add made it,
/// held past the call that made it as a dead add's claim stands.
fn the_claim_of_an_interrupted_add(
    common: &Path,
    destination: &Path,
) -> StageClaim {
    let made: StageClaim =
        claim_stage_for_add_as(common, destination, &dead_copy_owner()).expect("claim");
    let path: PathBuf = made.path.clone();
    let container: PathBuf = made.container().to_path_buf();
    let record: PathBuf = made.path.with_extension("add");
    // The add's own work is done by nobody in this control, so the claim outlives the call.
    std::mem::forget(made);
    return StageClaim::adopted(path.as_path(), container.as_path(), Some(record.as_path()))
        .expect("the claim");
}

/// The stage a copy leaves when a kill reaches it halfway:
/// a payload and the registration of the worktree it was made for,
/// and no journal.
fn half_filled_stage(container: &Path) {
    create_private_directory(container).expect("container");
    let payload: PathBuf = container.join("payload");
    create_private_directory(payload.as_path()).expect("payload");
    std::fs::write(payload.join("data"), b"staged").expect("data");
    std::fs::write(container.join("registration"), b"the worktree it is for")
        .expect("registration");
}

/// A stage a live command is filling under a dead add's own claim is kept,
/// and the line says which command fills it.
///
/// What holds it:
///  the reaping asks the journal root for a `.taking` marker of this stage's claim whose owner runs,
/// before it judges the claim's owner or anything else about the folder.
#[test]
fn a_stage_a_live_command_is_filling_is_kept() {
    let (root, common, destination) = scene("reap-filled-by-a-live-command");
    let claim: StageClaim =
        the_claim_of_an_interrupted_add(common.as_path(), destination.as_path());
    // The command that finishes the owed copy takes the marker before it stages, and holds it until the copy ends.
    let taking = take_the_copy(
        journal_root(common.as_path()).as_path(),
        claim.path.as_path(),
    )
    .expect("the journal root is readable")
    .expect("no other command holds this copy");
    half_filled_stage(claim.container());
    let container: PathBuf = claim.container().to_path_buf();
    let notices: Vec<String> = reap_abandoned_stages(common.as_path()).expect("reaped");
    assert!(
        container.exists(),
        "a live command is filling this stage, whoever the claim names"
    );
    assert!(
        notices.iter().any(|notice: &String| {
            return !notice.contains("removed the stage")
                && notice.contains("the command filling it");
        }),
        "the line says what fills it: {notices:?}"
    );
    drop(taking);
    remove(root.as_path());
}

/// A stage another live process is filling is kept,
/// and the line names that process.
///
/// What holds it:
///  the marker in the journal root is judged by its own owner,
///  and the owner here is a process this control started and ended by the handle it holds,
///  never its own thread:
///  the marker of one command keeps a stage from another command's reaping
///  (issue 6703).
#[test]
fn a_stage_another_live_process_is_filling_is_kept() {
    let (root, common, destination) = scene("reap-filled-by-another-process");
    let claim: StageClaim =
        the_claim_of_an_interrupted_add(common.as_path(), destination.as_path());
    half_filled_stage(claim.container());
    let container: PathBuf = claim.container().to_path_buf();
    // What: a process of its own that holds the marker, ended by the handle this control holds.
    // Why:  the regression the marker answers is a stage one command fills read by another command's reaping, so a
    //  marker whose owner is this test's own thread would leave that shape uncontrolled.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const filler = spawnOwnedQuiet(new Command('sleep').arg(THE_HOLD_SECONDS));
    // ```
    let mut command: std::process::Command = std::process::Command::new("sleep");
    command.arg(THE_HOLD_SECONDS);
    let mut filler: std::process::Child =
        crate::test_support::spawn_owned_quiet(&mut command).expect("a filler process");
    let filler_pid: i64 = i64::from(filler.id());
    let owner: CopyOwner = crate::worktree_copy_owner::copy_owner_of_process(filler.id())
        .expect("the filler's identity");
    let marker: PathBuf = journal_root(common.as_path()).join(format!(
        "{}.{}.taking",
        claim.identifier(),
        owner.token()
    ));
    std::fs::write(marker.as_path(), owner.token().as_bytes()).expect("the filler's marker");
    let notices: Vec<String> = reap_abandoned_stages(common.as_path()).expect("reaped");
    filler
        .kill()
        .expect("the filler is ended by the handle this control holds");
    filler.wait().expect("the filler is reaped");
    assert!(
        container.exists(),
        "a live command fills this stage, whoever the claim names: {notices:?}"
    );
    assert!(
        notices.iter().any(|notice: &String| {
            return notice.contains("the command filling it")
                && notice.contains(format!("process {filler_pid}").as_str())
                && !notice.contains("removed the stage");
        }),
        "the line names the process that fills it: {notices:?}"
    );
    remove(root.as_path());
}

/// A stage whose filling command died is removable again,
/// so a marker no process holds can never keep a folder for ever.
///
/// What holds it:
///  the marker is judged by its own owner,
/// and a marker whose owner is gone holds nothing.
#[test]
fn a_stage_whose_filling_command_died_is_removable_again() {
    let (root, common, destination) = scene("reap-filler-died");
    let claim: StageClaim =
        the_claim_of_an_interrupted_add(common.as_path(), destination.as_path());
    half_filled_stage(claim.container());
    let container: PathBuf = claim.container().to_path_buf();
    // A command killed after it took the copy leaves its marker behind, and its name carries the owner that is gone.
    let dead: CopyOwner = dead_copy_owner();
    let marker: PathBuf = journal_root(common.as_path()).join(format!(
        "{}.{}.taking",
        claim.identifier(),
        dead.token()
    ));
    std::fs::write(marker.as_path(), dead.token().as_bytes()).expect("the marker a kill left");
    let notices: Vec<String> = reap_abandoned_stages(common.as_path()).expect("reaped");
    assert!(
        !container.exists(),
        "nothing fills this stage, so it goes: {notices:?}"
    );
    remove(root.as_path());
}

/// A symbolic link standing at a stage's name is kept with what it points at,
/// because the stage's name is the wrapper's own private folder and nothing else.
///
/// What holds it:
///  the arm that removes a stage whose maker is gone asks `assert_private_path` first,
///  as the arm that removes a copy's stage does.
#[test]
fn a_link_at_the_stages_name_is_kept_and_what_it_points_at_stands() {
    let (root, common, destination) = scene("reap-link-at-the-name");
    let claim: StageClaim =
        the_claim_of_an_interrupted_add(common.as_path(), destination.as_path());
    let elsewhere: PathBuf = root.join("somebody-elses-folder");
    create_private_directory(elsewhere.as_path()).expect("the other folder");
    std::fs::write(elsewhere.join("a-file"), b"not the wrapper's")
        .expect("a file of the other folder");
    symlink(elsewhere.as_path(), claim.container()).expect("a link at the stage's name");
    let notices: Vec<String> = reap_abandoned_stages(common.as_path()).expect("reaped");
    assert!(
        elsewhere.join("a-file").exists(),
        "the file the link points at never goes: {notices:?}"
    );
    assert!(
        claim.container().exists(),
        "the link itself is not removed either: {notices:?}"
    );
    assert!(
        notices.iter().any(|notice: &String| {
            return notice.contains("was not changed")
                && notice.contains("does not hold a private directory of this account")
                && !notice.contains("chmod -R u+w");
        }),
        "the line says what stands there: {notices:?}"
    );
    remove(root.as_path());
}

/// A stage that cannot be removed is kept and named,
/// and the pass goes on with the next one,
/// where the release before this round kept and named it too.
///
/// What holds it:
///  the removal's failure is written as a notice and the claim stays,
///  rather than ending the pass.
#[test]
fn a_stage_that_cannot_be_removed_is_kept_and_named() {
    let (root, common, destination) = scene("reap-removal-refused");
    let claim: StageClaim =
        the_claim_of_an_interrupted_add(common.as_path(), destination.as_path());
    half_filled_stage(claim.container());
    let container: PathBuf = claim.container().to_path_buf();
    let parent: PathBuf = container
        .parent()
        .expect("the worktrees folder")
        .to_path_buf();
    // A directory cannot be unlinked from a folder this account cannot write, so the removal's last step is refused.
    std::fs::set_permissions(parent.as_path(), std::fs::Permissions::from_mode(0o500))
        .expect("the folder the stage stands in is read-only");
    let reaped: Result<Vec<String>, crate::worktree_copy_error::WorktreeCopyError> =
        reap_abandoned_stages(common.as_path());
    // The folder is writable again before anything is asserted, so a failure leaves the fixture removable.
    std::fs::set_permissions(parent.as_path(), std::fs::Permissions::from_mode(0o700))
        .expect("the folder is writable again");
    let notices: Vec<String> =
        reaped.expect("a stage that cannot be removed is not the command's failure");
    assert!(container.exists(), "the folder stands: {notices:?}");
    assert!(claim.path.exists(), "its claim stands too: {notices:?}");
    assert!(
        notices.iter().any(|notice: &String| {
            return notice.contains("removing it was refused");
        }),
        "the line says it could not be removed: {notices:?}"
    );
    remove(root.as_path());
}

/// A record of a stage's object whose claim cannot be looked up is kept,
/// because a failed lookup proves nothing about the claim.
///
/// What holds it:
///  the sweep reads the claim's own metadata and treats only "not there" as absent.
#[test]
fn a_record_whose_claim_cannot_be_looked_up_is_kept() {
    let (root, common, _destination) = scene("reap-record-lookup-failed");
    let journal: PathBuf = journal_root(common.as_path());
    std::fs::create_dir_all(journal.as_path()).expect("the journal root");
    let identifier: &str = "00000000-0000-4000-8000-000000000000";
    let maker: PathBuf = journal.join(format!("{identifier}.maker"));
    std::fs::write(maker.as_path(), b"a record of a process").expect("the record");
    // A link at the claim's name that points at nothing is a claim `Path::exists` cannot find, while the directory
    // entry itself stands: no error but absence is no evidence that no claim names the record.
    symlink(
        root.join("a-claim-that-is-not-there"),
        journal.join(format!("{identifier}.stage")),
    )
    .expect("the link at the claim's name");
    let removed: bool = remove_records_nothing_claims(journal.as_path()).expect("swept");
    assert!(
        !removed,
        "a record whose claim cannot be looked up is not swept"
    );
    assert!(maker.exists(), "the record still stands");
    remove(root.as_path());
}

/// A stage a pending journal names is kept even when the claim beside it is an add's and its maker is gone,
/// because the journal's own recovery resumes that copy.
///
/// What holds it:
///  the reaping asks at the claim whether a pending journal names the stage,
///  and a journal written for it is never a stage this pass removes.

/// What:
///  The hold a control's filler process sleeps with.
/// Why:
///   A filler that outlives its control sleeps a minute and never loops,
///   so the run's own end leaves nothing spinning behind a control that panicked.
const THE_HOLD_SECONDS: &str = "60";

/// A stage whose name is reached through a link above it is kept with what it holds,
/// because the name must be the stage's own canonical path and not only a plain last component.
///
/// What holds it:
///  `assert_private_path` compares the name's canonical path with the name itself,
///  so a stage reached through a linked parent is refused even when the last component is a directory this account owns.
///  A control that planted a link at the final component alone would stay green while that check was narrowed
///  (the alpha.56 read's L8).
#[test]
fn a_stage_reached_through_a_link_above_it_is_kept_and_what_it_holds_stands() {
    let (root, common, destination) = scene("reap-link-above-the-name");
    let claim: StageClaim =
        the_claim_of_an_interrupted_add(common.as_path(), destination.as_path());
    let container: PathBuf = claim.container().to_path_buf();
    // What: the folder the stage's name really reaches, standing somewhere else.
    // Why:  the last component is a plain directory this account made, and only the path above it is a link, which is
    //  the shape a check of the last component alone lets through.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const elsewhere = root.join('somebody-elses-folder');
    // ```
    let elsewhere: PathBuf = root.join("somebody-elses-folder");
    create_private_directory(elsewhere.as_path()).expect("the other folder");
    create_private_directory(
        elsewhere
            .join(container.file_name().expect("a name"))
            .as_path(),
    )
    .expect("the stage's real folder");
    std::fs::write(
        elsewhere
            .join(container.file_name().expect("a name"))
            .join("a-file"),
        b"not the wrapper's",
    )
    .expect("a file inside it");
    let parent: PathBuf = container
        .parent()
        .expect("the worktrees folder")
        .to_path_buf();
    std::fs::remove_dir(parent.as_path()).expect("the empty folder beside the destination");
    symlink(elsewhere.as_path(), parent.as_path())
        .expect("a link where the destination parent was");
    let notices: Vec<String> = reap_abandoned_stages(common.as_path()).expect("reaped");
    assert!(
        elsewhere
            .join(container.file_name().expect("a name"))
            .join("a-file")
            .exists(),
        "the file the name reaches never goes: {notices:?}"
    );
    assert!(
        notices.iter().any(|notice: &String| {
            return notice.contains("was not changed")
                && notice.contains("does not hold a private directory of this account")
                && !notice.contains("chmod -R u+w");
        }),
        "the line says what the name reaches: {notices:?}"
    );
    std::fs::remove_file(parent.as_path()).expect("the link goes before the fixture");
    remove(root.as_path());
}

/// A stage a pending journal names is kept even when the claim beside it is an add's and its maker is gone,
/// because the journal's own recovery resumes that copy.
///
/// What holds it:
///  the reaping asks at the claim whether a pending journal names the stage,
///  and a journal written for it is never a stage this pass removes.
#[test]
fn a_journaled_stage_of_an_add_is_kept_and_says_nothing() {
    let (root, common, destination) = scene("reap-journaled-add-stage");
    let source: PathBuf = crate::test_support::repository(root.as_path(), "source");
    std::fs::write(source.join(".gitignore"), b"cache/\n").expect("gitignore");
    std::fs::create_dir_all(source.join("cache")).expect("cache");
    std::fs::write(source.join("cache/data"), b"payload").expect("data");
    let claim: StageClaim =
        the_claim_of_an_interrupted_add(common.as_path(), destination.as_path());
    let snapshot = crate::worktree_copy_stage::stage_ignored_snapshot(
        &crate::test_support::git_context(),
        source.as_path(),
        claim.container(),
        &[],
        &crate::worktree_copy_selection::CopySelection::Ignored,
    )
    .expect("staged");
    let pending = crate::worktree_copy_journal::create_journal(
        common.as_path(),
        destination.as_path(),
        &snapshot,
    )
    .expect("journal");
    let notices: Vec<String> = reap_abandoned_stages(common.as_path()).expect("reaped");
    assert!(
        snapshot.stage_container.exists(),
        "the journal owns the stage: {notices:?}"
    );
    assert!(pending.path.exists(), "the journal stands");
    assert!(
        !notices.iter().any(|notice: &String| {
            return notice.contains("removed the stage");
        }),
        "nothing was removed: {notices:?}"
    );
    remove(root.as_path());
}

/// The claim file a stage's claim names,
/// and the words of its own line.
#[test]
fn the_claim_a_control_makes_names_the_container_its_stage_stands_in() {
    let (root, common, destination) = scene("reap-claim-shape");
    let claim: StageClaim =
        the_claim_of_an_interrupted_add(common.as_path(), destination.as_path());
    assert!(claim.path.exists());
    assert!(
        claim
            .container()
            .file_name()
            .expect("a name")
            .to_string_lossy()
            .starts_with(".cli-git-worktree-copy-")
    );
    assert!(claim.path.with_extension("add").exists(), "an add made it");
    remove(root.as_path());
}
