//! Controls for narrowing an upload plan to the objects a push introduces,
//! against repositories built by real Git.

use super::*;
use crate::reading_what_git_saved_on_disk::finding_the_git_folders::repository_location_without_git::read_layout_in;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture;
use monochromatic_disposable_test_folders::folders_child_processes_and_sinks_a_test_throws_away::disposable_test_folders::{
    remove,
};
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::fixture_environment_naming_a_cache_place::isolated_overlay;
use monochromatic_git_policy_test_fixtures::the_fixtures_a_git_policy_test_starts::git_fixtures_shared_by_the_controls::fixture_git_commands::with_no_account_setting::{
    git,
    git_output,
};
use crate::waits_logs_names_and_checksums_used_everywhere::recording_where_a_push_spent_its_time::push_step_clock::{
    PushStepClock,
    git_lfs_started,
};
use std::ffi::OsString;
use std::path::{
    Path,
    PathBuf,
};

/// The object name that the `n`-th fixture pointer names.
fn oid(n: u8) -> String {
    return format!("{n:02x}").repeat(32);
}

/// Commit `files` (path,
/// text) and return the commit's name.
fn commit(
    repo: &Path,
    files: &[(&str, String)],
    message: &str,
) -> String {
    for (path, text) in files {
        let target: PathBuf = repo.join(path);
        std::fs::create_dir_all(target.parent().expect("a parent")).expect("directories");
        std::fs::write(target, text).expect("file");
    }
    git(repo, &["add", "--all"]);
    git(
        repo,
        &[
            "commit",
            "--quiet",
            "--allow-empty",
            &format!("--message={message}"),
        ],
    );
    return String::from_utf8(git_output(repo, &["rev-parse", "HEAD"]).stdout)
        .expect("UTF-8")
        .trim()
        .to_owned();
}

/// The pointer file text for the `n`-th object.
fn pointer(n: u8) -> String {
    return format!(
        "version https://git-lfs.github.com/spec/v1\noid sha256:{}\nsize 10\n",
        oid(n)
    );
}

/// Put the `n`-th object into the local LFS storage,
/// as `git lfs` would have when it cleaned the file.
fn store(
    repo: &Path,
    n: u8,
) {
    let name: String = oid(n);
    let directory: PathBuf = repo
        .join(".git/lfs/objects")
        .join(&name[..2])
        .join(&name[2..4]);
    std::fs::create_dir_all(&directory).expect("storage");
    std::fs::write(directory.join(&name), b"0123456789").expect("object");
}

/// A repository whose `origin/main` tracking ref is at `known` and whose `main` is at `tip`:
///  `known` holds pointer 1,
/// `tip` adds a plain file only,
/// `with_pointer` (on a branch `feature`) adds pointer 2.
fn world(root: &Path) -> (PathBuf, String, String, String) {
    let repo: PathBuf = root.join("repo");
    std::fs::create_dir(&repo).expect("dir");
    git(
        repo.as_path(),
        &["init", "--quiet", "--initial-branch=main"],
    );
    store(repo.as_path(), 1);
    let known: String = commit(repo.as_path(), &[("assets/one.bin", pointer(1))], "known");
    git(
        repo.as_path(),
        &["update-ref", "refs/remotes/origin/main", known.as_str()],
    );
    let tip: String = commit(
        repo.as_path(),
        &[("docs/readme.txt", String::from("text\n"))],
        "plain",
    );
    git(repo.as_path(), &["checkout", "--quiet", "-b", "feature"]);
    let with_pointer: String = commit(repo.as_path(), &[("assets/two.bin", pointer(2))], "pointer");
    git(repo.as_path(), &["checkout", "--quiet", "main"]);
    return (repo, known, tip, with_pointer);
}

/// A plan for `origin` with these refs,
/// stopping at the tracking refs the destination confirmed.
fn plan_stopping_at(
    refs: &[&str],
    confirmed: &[&str],
    full_scan: bool,
    everything: bool,
) -> UploadPlan {
    return UploadPlan {
        remotes: vec![OsString::from("origin")],
        refs: refs.iter().map(OsString::from).collect(),
        everything,
        submodules: false,
        lfs_server: None,
        full_scan,
        confirmed_tracking_refs: confirmed
            .iter()
            .map(|name| {
                return (*name).to_owned();
            })
            .collect(),
        objects: None,
    };
}

/// A plan for `origin` with these refs,
/// stopping at `origin/main` unless it is asked to scan everything.
fn plan(
    refs: &[&str],
    full_scan: bool,
    everything: bool,
) -> UploadPlan {
    let confirmed: &[&str] = if full_scan {
        &[]
    } else {
        &["refs/remotes/origin/main"]
    };
    return plan_stopping_at(refs, confirmed, full_scan, everything);
}

/// Narrow with the layout found from the repository's files.
fn narrow(
    repo: &Path,
    plan: UploadPlan,
) -> Option<UploadPlan> {
    // The hermetic overlay removes the system file, which the readers would otherwise have to learn from the real Git first.
    let layout = read_layout_in(repo, isolated_overlay().as_slice());
    return narrow_plan(plan, layout.as_ref());
}

/// A push that adds no pointer starts nothing:
/// the plan narrows to no upload at all.
#[test]
fn a_push_that_adds_no_pointer_uploads_nothing() {
    let root = fixture("lfs-object-plan-none");
    let (repo, _known, _tip, _with_pointer) = world(root.as_path());
    assert_eq!(narrow(repo.as_path(), plan(&["main"], false, false)), None);
    assert_eq!(
        narrow(repo.as_path(), plan(&["refs/heads/main"], false, false)),
        None,
        "a full ref name reads the same"
    );
    assert_eq!(
        narrow(repo.as_path(), plan(&["HEAD"], false, false)),
        None,
        "and so does HEAD"
    );
    remove(root.as_path());
}

/// A push that adds one pointer names exactly that object and nothing the tracking ref already reaches.
#[test]
fn a_push_that_adds_one_pointer_names_that_object() {
    let root = fixture("lfs-object-plan-one");
    let (repo, _known, _tip, _with_pointer) = world(root.as_path());
    store(repo.as_path(), 2);
    let narrowed: UploadPlan =
        narrow(repo.as_path(), plan(&["feature"], false, false)).expect("something to upload");
    assert_eq!(narrowed.objects, Some(vec![oid(2)]));
    let runs = narrowed.runs(std::ffi::OsStr::new("origin"));
    let expected: Vec<OsString> = ["push", "--object-id", "origin", oid(2).as_str()]
        .iter()
        .map(OsString::from)
        .collect();
    assert_eq!(runs, vec![expected]);
    remove(root.as_path());
}

/// A pushed commit named by its full object name reads like a branch name:
/// the service pushes later commits that way,
/// and the scan names only what that commit adds.
#[test]
fn a_commit_named_by_its_full_object_name_is_read_the_same() {
    let root = fixture("lfs-object-plan-full-name");
    let (repo, _known, _tip, with_pointer) = world(root.as_path());
    store(repo.as_path(), 2);
    let narrowed: UploadPlan = narrow(repo.as_path(), plan(&[with_pointer.as_str()], false, false))
        .expect("something to upload");
    assert_eq!(narrowed.objects, Some(vec![oid(2)]));
    remove(root.as_path());
}

/// When the tracking refs cannot be trusted the whole history of the pushed refs is read,
/// so the older pointer is named too.
#[test]
fn an_untrusted_destination_scans_the_whole_history() {
    let root = fixture("lfs-object-plan-full");
    let (repo, _known, _tip, _with_pointer) = world(root.as_path());
    store(repo.as_path(), 2);
    let narrowed: UploadPlan =
        narrow(repo.as_path(), plan(&["feature"], true, false)).expect("something to upload");
    assert_eq!(narrowed.objects, Some(vec![oid(1), oid(2)]));
    let mirrored: UploadPlan =
        narrow(repo.as_path(), plan(&[], true, true)).expect("something to upload");
    assert_eq!(
        mirrored.objects,
        Some(vec![oid(1), oid(2)]),
        "a mirror push reads every ref"
    );
    remove(root.as_path());
}

/// What:
///  A tracking ref the destination moved on drops itself and nothing else,
/// so the push names only the object it adds even though `git-lfs` is asked to scan everything.
/// Why:
///   This is the path the integration pass found:
///  a clone whose tracking ref for another branch is behind
///  the destination read the whole history (21 batch requests and 2052 objects on a 2000-commit fixture) where `main`
///  named one object in one request.
#[test]
fn a_stale_tracking_ref_does_not_drag_the_known_history_in() {
    let root = fixture("lfs-object-plan-stale");
    let (repo, _known, _tip, _with_pointer) = world(root.as_path());
    store(repo.as_path(), 2);
    // The destination reports `origin/main` at the commit held here and `origin/other` further on, so only the first
    //  ref is evidence and only it may be stopped at.
    let narrowed: UploadPlan = narrow(
        repo.as_path(),
        plan_stopping_at(&["feature"], &["refs/remotes/origin/main"], true, false),
    )
    .expect("something to upload");
    assert_eq!(
        narrowed.objects,
        Some(vec![oid(2)]),
        "only the object the push adds is named"
    );
    remove(root.as_path());
}

/// A pointer whose object is not in the local storage leaves the plan as it was,
/// so `git-lfs` words the failure.
#[test]
fn a_pointer_without_its_local_object_is_left_to_git_lfs() {
    let root = fixture("lfs-object-plan-missing");
    let (repo, _known, _tip, _with_pointer) = world(root.as_path());
    let original: UploadPlan = plan(&["feature"], false, false);
    assert_eq!(narrow(repo.as_path(), original.clone()), Some(original));
    remove(root.as_path());
}

/// Anything the readers decline leaves the plan as it was:
/// no layout,
/// a ref that does not resolve,
/// a revision expression.
#[test]
fn what_the_readers_decline_leaves_the_plan_to_git_lfs() {
    let root = fixture("lfs-object-plan-decline");
    let (repo, _known, _tip, _with_pointer) = world(root.as_path());
    for refs in [
        vec!["nosuchref"],
        vec!["main~1"],
        vec!["main^{tree}"],
        vec!["feature", "nosuchref"],
    ] {
        let original: UploadPlan = plan(&refs, false, false);
        assert_eq!(
            narrow(repo.as_path(), original.clone()),
            Some(original),
            "{refs:?}"
        );
    }
    let original: UploadPlan = plan(&["feature"], false, false);
    assert_eq!(
        narrow_plan(original.clone(), None),
        Some(original),
        "no layout"
    );
    remove(root.as_path());
}

/// The word the push's line would hold had `git-lfs` started on what `narrowing` answered.
fn word_of(narrowing: impl FnOnce()) -> String {
    let clock = PushStepClock::starting();
    crate::combining_two_versions_of_the_same_file::rerunning_a_merge_word_by_word::word_level_second_pass::tests::await_it(
        clock.timing(async {
            narrowing();
            git_lfs_started();
        }),
    );
    return clock
        .close()
        .fields()
        .rsplit_once("git_lfs=")
        .expect("the field")
        .1
        .to_owned();
}

/// Each way the scan ends leaves its own word for the push's line.
#[test]
fn the_scan_names_why_it_declined() {
    let root = fixture("lfs-object-plan-words");
    let (repo, _known, _tip, with_pointer) = world(root.as_path());
    let narrowed = |refs: &[&str]| {
        return word_of(|| {
            let _ = narrow(repo.as_path(), plan(refs, false, false));
        });
    };
    assert_eq!(narrowed(&["nosuchref"]), "unreadable_tip");
    assert_eq!(narrowed(&["feature"]), "object_not_stored");
    store(repo.as_path(), 2);
    assert_eq!(narrowed(&["feature"]), "found_objects");
    assert_eq!(
        word_of(|| {
            let _ = narrow_plan(plan(&["feature"], false, false), None);
        }),
        "no_layout"
    );
    // The blob the scan has to read is taken out of the store, so the scan gives up on it.
    let blob: String = String::from_utf8(
        git_output(
            repo.as_path(),
            &[
                "rev-parse",
                format!("{with_pointer}:assets/two.bin").as_str(),
            ],
        )
        .stdout,
    )
    .expect("UTF-8")
    .trim()
    .to_owned();
    std::fs::remove_file(repo.join(".git/objects").join(&blob[..2]).join(&blob[2..]))
        .expect("the blob is loose");
    assert_eq!(narrowed(&["feature"]), "scan_gave_up");
    remove(root.as_path());
}
