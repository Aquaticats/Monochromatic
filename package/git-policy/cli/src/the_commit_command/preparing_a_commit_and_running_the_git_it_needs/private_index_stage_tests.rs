//! Controls for the private index a commit's corrections are written into:
//!  how many Git starts a pass of many corrections costs,
//!  and that every correction still reaches the entry Git reads.

use super::*;
/// The fixtures and the repository makers.
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
/// The Git context whose starts a control counts.
use crate::the_real_git_and_the_stand_ins_a_control_starts::recording_git::{
    recorded_starts,
    recording_context,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::git;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_repository_makers::repository;
use crate::the_real_git_and_the_stand_ins_a_control_starts::git_fixtures_shared_by_the_controls::git_context;
use std::path::{
    Path,
    PathBuf,
};
use std::rc::Rc;

/// The corrections of one pass write their blobs and their entries in two Git starts,
/// not two for each correction,
/// and the private index still holds every corrected blob.
/// Why:
///  A final-newline or markdown pass corrects thousands of files,
/// and a `hash-object` and an `update-index` for each of them cost two processes per file
/// (issue 6358).
///  The entries are checked against real Git,
/// so a batch that wrote nothing cannot pass this control.
#[test]
fn a_pass_of_corrections_writes_its_blobs_and_entries_in_two_starts() {
    let root: PathBuf = fixture("private-index-stage-many");
    let repo: PathBuf = repository(root.as_path(), "repo");
    // Three corrected files: a start per correction would show as three blob writes and three entry writes.
    let names: [&str; 3] = ["a.txt", "b.txt", "c.txt"];
    let mut corrections: Vec<Correction> = Vec::new();
    for name in names {
        std::fs::write(repo.join(name), format!("{name}\n")).expect("file");
        corrections.push(Correction {
            path: name.as_bytes().to_vec(),
            mode: CandidateMode::Regular,
            before: Rc::from(format!("{name}\n").into_bytes()),
            after: Rc::from(format!("{name} corrected\n").into_bytes()),
        });
    }
    git(repo.as_path(), &["add", "--", "a.txt", "b.txt", "c.txt"]);
    // The private index a commit writes into is a copy of the real one, as the preparation makes it.
    let index: PathBuf = root.join("commit.index");
    std::fs::copy(repo.join(".git/index"), index.as_path()).expect("index copy");
    // The context whose Git logs every start and then runs the real Git, and which names a scratch place for the
    // bytes a request feeds its child, because the fixture's own Git starts before any repository is known.
    let (mut recording, log): (GitContext, PathBuf) = recording_context(root.as_path());
    recording.common_dir = Some(monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_root());
    let stage: PrivateStage<'_> = PrivateStage {
        context: &recording,
        cwd: repo.as_path(),
        index: index.as_path(),
        object_directory: None,
    };
    // What: the pass hands every correction of it over in one call, which is what the commit path does.
    // Why:  the control's subject is how many Git starts that one call costs, measured rather than reasoned about.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // await stageCorrections(stage, corrections);
    // ```
    stage_corrections(&stage, corrections.as_slice()).expect("the pass is staged");
    let starts: Vec<String> = recorded_starts(log.as_path());
    let blobs: Vec<&String> = starts
        .iter()
        .filter(|start| return start.starts_with("hash-object"))
        .collect();
    let entries: Vec<&String> = starts
        .iter()
        .filter(|start| return start.starts_with("update-index"))
        .collect();
    assert_eq!(
        (blobs.len(), entries.len()),
        (1, 1),
        "one blob write and one entry write for the whole pass: {starts:?}"
    );
    assert_eq!(starts.len(), 2, "the pass starts no other Git: {starts:?}");
    // Every corrected path's entry names the blob of its corrected bytes, read from the private index afterwards.
    for (position, name) in names.iter().enumerate() {
        let settled: Option<(String, String)> = settled_correction_entry(
            &stage,
            repo.as_path(),
            index.as_path(),
            corrections[position].path.as_slice(),
        );
        let Some((mode, oid)) = settled else {
            panic!("the private index holds no entry for {name}");
        };
        assert_eq!(mode, "100644");
        assert_eq!(
            oid,
            crate::the_real_git_and_the_stand_ins_a_control_starts::a_blob_name_the_host_git_gives::blob_name_the_host_git_gives(
                repo.as_path(),
                // The scratch file this one name is read from, per path so no read races another.
                root.join(format!("corrected-{name}")).as_path(),
                format!("{name} corrected\n").as_bytes(),
            ),
            "the entry of {name} names its corrected bytes"
        );
    }
    remove(root.as_path());
}

/// A correction whose path holds a newline still reaches the private index.
/// Why:
///  A newline cannot travel in the line list `hash-object --stdin-paths` reads,
///  so such a path takes the per-correction way,
///  and a batch that refused it would leave the person's correction out of the commit.
#[test]
fn a_correction_path_holding_a_newline_still_reaches_the_private_index() {
    let root: PathBuf = fixture("private-index-stage-newline");
    let repo: PathBuf = repository(root.as_path(), "repo");
    // The one path the batch cannot name in its line list.
    let path: &[u8] = b"new\nline.txt";
    std::fs::write(repo.join("new\nline.txt"), b"told\n").expect("file");
    git(repo.as_path(), &["add", "--", "new\nline.txt"]);
    let index: PathBuf = root.join("commit.index");
    std::fs::copy(repo.join(".git/index"), index.as_path()).expect("index copy");
    // What: the context the private Git starts run in, made once so the stage can lend it.
    // Why:  a stage lends the context rather than owning it, so a temporary would be dropped before the write.
    //
    // In TS you'd write (pseudocode):
    // ```ts
    // const context = gitContext();
    // ```
    let context: GitContext = git_context();
    let stage: PrivateStage<'_> = PrivateStage {
        context: &context,
        cwd: repo.as_path(),
        index: index.as_path(),
        object_directory: None,
    };
    let correction: Correction = Correction {
        path: path.to_vec(),
        mode: CandidateMode::Regular,
        before: Rc::from(b"told\n".as_slice()),
        after: Rc::from(b"told twice\n".as_slice()),
    };
    stage_correction(&stage, &correction).expect("a correction is staged");
    let settled: Option<(String, String)> =
        settled_correction_entry(&stage, repo.as_path(), index.as_path(), path);
    let Some((mode, oid)) = settled else {
        panic!("the private index holds no entry for the name with a newline");
    };
    assert_eq!(mode, "100644");
    assert_eq!(
        oid,
        crate::the_real_git_and_the_stand_ins_a_control_starts::a_blob_name_the_host_git_gives::blob_name_the_host_git_gives(
            repo.as_path(),
            root.join("corrected-newline.txt").as_path(),
            b"told twice\n",
        ),
        "the entry names the corrected bytes of the name with a newline"
    );
    remove(root.as_path());
}

/// The mode and object the private index holds for one path,
/// read with the settled-entry reader the completion step uses.
/// Why:
///   The control asks the production reader rather than parsing the index itself,
///  so the entry it checks is the entry a landing later installs.
fn settled_correction_entry(
    stage: &PrivateStage<'_>,
    cwd: &Path,
    index: &Path,
    path: &[u8],
) -> Option<(String, String)> {
    // The reader takes the context the stage runs in, so both read the same repository.
    return crate::the_commit_command::preparing_a_commit_and_running_the_git_it_needs::commit_worktree_records::settled_entry(stage.context, cwd, index, path)
        .expect("the private index is listed");
}
